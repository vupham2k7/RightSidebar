//! Password vault data model, RFC-4180 CSV importer, and domain matcher.

use std::fmt;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::adblock::extract_host_and_path;
use crate::config::new_id;

const URL_HEADERS: &[&str] = &[
    "url", "login_uri", "website", "origin", "uri", "hostname", "web site", "address", "host",
];
const USER_HEADERS: &[&str] = &[
    "username", "login_username", "user", "login", "email", "e-mail", "account", "login name", "user name",
];
const PASS_HEADERS: &[&str] = &[
    "password", "login_password", "pass", "pwd", "secret", "passcode",
];
const NAME_HEADERS: &[&str] = &["name", "title", "service", "site", "label", "description"];
const NOTE_HEADERS: &[&str] = &["note", "notes", "extra", "comment", "comments"];

const SECOND_LEVEL_SUFFIXES: &[&str] = &[
    "co.uk", "org.uk", "ac.uk", "com.vn", "edu.vn", "gov.vn", "org.vn", "net.vn",
    "com.au", "edu.au", "gov.au", "co.jp", "ne.jp", "or.jp", "com.sg", "com.cn",
];

/// Errors returned by vault operations.
#[derive(Debug)]
pub enum VaultError {
    Io(std::io::Error),
    Codec(String),
    Cipher(String),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "Vault I/O error: {e}"),
            Self::Codec(s) => write!(f, "Vault data error: {s}"),
            Self::Cipher(s) => write!(f, "Vault encryption error: {s}"),
        }
    }
}

impl std::error::Error for VaultError {}

/// Abstraction over platform encryption (Windows DPAPI in the desktop app).
pub trait VaultCipher {
    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, VaultError>;
    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, VaultError>;
}

/// A single credential record stored locally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PasswordEntry {
    pub id: String,
    pub name: String,
    pub url: String,
    pub host: String,
    pub username: String,
    pub password: String,
    pub note: String,
}

/// Extracts the registrable domain (e.g. `accounts.google.com` -> `google.com`).
///
/// ```
/// use rightsidebar_core::vault::registrable_domain;
/// assert_eq!(registrable_domain("accounts.google.com"), "google.com");
/// assert_eq!(registrable_domain("portal.example.com.vn"), "example.com.vn");
/// ```
pub fn registrable_domain(host: &str) -> String {
    let lower = host.trim().to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() <= 2 {
        return lower;
    }
    let last_two = format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
    if SECOND_LEVEL_SUFFIXES.contains(&last_two.as_str()) && parts.len() >= 3 {
        return format!("{}.{last_two}", parts[parts.len() - 3]);
    }
    last_two
}

/// Finds vault entries matching `page_url`, ranked by exact host, registrable domain, or alias.
pub fn find_matches_for_url(entries: &[PasswordEntry], page_url: &str) -> Vec<PasswordEntry> {
    let Some((page_host, _)) = extract_host_and_path(page_url) else {
        return Vec::new();
    };
    let page_host = page_host.to_ascii_lowercase();
    let page_root = registrable_domain(&page_host);

    let mut scored: Vec<(i32, &PasswordEntry)> = Vec::new();
    for e in entries {
        if e.username.is_empty() && e.password.is_empty() {
            continue;
        }
        let h = if e.host.is_empty() {
            extract_host_and_path(&e.url)
                .map(|(h, _)| h.to_ascii_lowercase())
                .unwrap_or_default()
        } else {
            e.host.to_ascii_lowercase()
        };
        if h.is_empty() {
            continue;
        }
        let r = registrable_domain(&h);
        let score = if h == page_host {
            100
        } else if !page_root.is_empty() && r == page_root {
            75
        } else if (page_root == "google.com" && r == "youtube.com")
            || (page_root == "youtube.com" && r == "google.com")
        {
            60
        } else {
            0
        };
        if score > 0 {
            scored.push((score, e));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.username.cmp(&b.1.username)));
    scored.into_iter().map(|(_, e)| e.clone()).collect()
}

/// Parses an RFC-4180 CSV exported by Chrome, Edge, Firefox, or Bitwarden.
pub fn parse_password_csv(content: &str) -> Vec<PasswordEntry> {
    let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    let rows = parse_rfc4180(content);
    if rows.len() < 2 {
        return Vec::new();
    }
    let header: Vec<String> = rows[0].iter().map(|h| h.trim().to_ascii_lowercase()).collect();
    let find_col = |aliases: &[&str]| -> Option<usize> {
        header.iter().position(|h| aliases.contains(&h.as_str()))
    };
    let url_col = find_col(URL_HEADERS);
    let user_col = find_col(USER_HEADERS);
    let pass_col = find_col(PASS_HEADERS);
    if url_col.is_none() || (user_col.is_none() && pass_col.is_none()) {
        return Vec::new();
    }
    let name_col = find_col(NAME_HEADERS);
    let note_col = find_col(NOTE_HEADERS);

    let mut out = Vec::with_capacity(rows.len().saturating_sub(1));
    for row in &rows[1..] {
        let get = |idx: Option<usize>| -> String {
            idx.and_then(|i| row.get(i)).map(|s| s.trim().to_string()).unwrap_or_default()
        };
        let url = get(url_col);
        let username = get(user_col);
        let password = get(pass_col);
        if url.is_empty() || (username.is_empty() && password.is_empty()) {
            continue;
        }
        let host = extract_host_and_path(&url)
            .map(|(h, _)| h.to_ascii_lowercase())
            .unwrap_or_else(|| {
                url.split('/').next().unwrap_or("").to_ascii_lowercase()
            });
        let name = {
            let n = get(name_col);
            if n.is_empty() { host.clone() } else { n }
        };
        out.push(PasswordEntry {
            id: new_id("pw"),
            name,
            url,
            host,
            username,
            password,
            note: get(note_col),
        });
    }
    out
}

/// Parses RFC-4180 CSV text handling quoted fields, escaped quotes, and CRLF/LF newlines.
pub fn parse_rfc4180(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    if row.iter().any(|f| !f.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    if row.iter().any(|f| !f.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if row.iter().any(|f| !f.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

/// Loads encrypted vault entries from disk using `cipher`.
pub fn load_encrypted(path: &Path, cipher: &dyn VaultCipher) -> Result<Vec<PasswordEntry>, VaultError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let encrypted = fs::read(path).map_err(VaultError::Io)?;
    if encrypted.is_empty() {
        return Ok(Vec::new());
    }
    let plain = cipher.decrypt(&encrypted)?;
    serde_json::from_slice(&plain).map_err(|e| VaultError::Codec(e.to_string()))
}

/// Saves vault entries encrypted via `cipher` atomically to disk.
pub fn save_encrypted(
    path: &Path,
    entries: &[PasswordEntry],
    cipher: &dyn VaultCipher,
) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(VaultError::Io)?;
    }
    let plain = serde_json::to_vec(entries).map_err(|e| VaultError::Codec(e.to_string()))?;
    let encrypted = cipher.encrypt(&plain)?;
    let tmp = path.with_extension("dat.tmp");
    fs::write(&tmp, encrypted).map_err(VaultError::Io)?;
    fs::rename(&tmp, path).map_err(VaultError::Io)
}

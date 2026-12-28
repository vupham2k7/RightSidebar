use proptest::prelude::*;
use rightsidebar_core::adblock::{extract_host_and_path, is_whitelisted, AdBlockEngine};
use rightsidebar_core::config::{normalize_config, normalize_http_url, SidebarConfig, SidebarItem};
use rightsidebar_core::vault::{
    find_matches_for_url, load_encrypted, parse_password_csv, registrable_domain, save_encrypted,
    PasswordEntry, VaultCipher, VaultError,
};
use tempfile::tempdir;

struct XorCipher;
impl VaultCipher for XorCipher {
    fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, VaultError> {
        Ok(plaintext.iter().map(|b| b ^ 0x5A).collect())
    }
    fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, VaultError> {
        Ok(ciphertext.iter().map(|b| b ^ 0x5A).collect())
    }
}

#[test]
fn config_defaults_are_clean_and_normalized() {
    let mut cfg = SidebarConfig::default();
    cfg.settings.panel_width_dip = 9999;
    cfg.settings.max_alive_pages = 0;
    cfg.settings.theme = "purple-neon".into();
    cfg.settings.backdrop = "unknown".into();
    cfg.settings.global_zoom_factor = f64::NAN;
    normalize_config(&mut cfg);

    assert_eq!(cfg.settings.panel_width_dip, 820);
    assert_eq!(cfg.settings.max_alive_pages, 2);
    assert_eq!(cfg.settings.theme, "dark");
    assert_eq!(cfg.settings.backdrop, "acrylic");
    assert_eq!(cfg.settings.global_zoom_factor, 1.0);
    assert_eq!(cfg.items[0].id, "gemini");
    assert!(cfg.items[0].is_system_pinned);
    assert!(!cfg.delete_item("gemini"));
}

#[test]
fn config_export_import_roundtrip() {
    let mut cfg = SidebarConfig::default();
    cfg.items.push(SidebarItem::shortcut(
        "sc-rust",
        "Rust",
        "https://www.rust-lang.org",
        true,
    ));
    let json = cfg.export_json().expect("export json");
    let html = cfg.export_netscape_html();
    let csv = cfg.export_csv();
    assert!(html.contains("NETSCAPE-Bookmark-file-1"));
    assert!(html.contains("rust-lang.org"));
    assert!(csv.starts_with('\u{FEFF}'));
    assert!(csv.contains("https://www.rust-lang.org"));

    let mut fresh = SidebarConfig::default();
    let (added, _) = fresh.import_json(&json, false).expect("merge import");
    assert_eq!(added, 1);
    assert!(fresh.find_shortcut("sc-rust").is_some());
}

#[test]
fn config_atomic_save_and_load() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("config.json");
    let mut cfg = SidebarConfig::default();
    cfg.settings.panel_width_dip = 512;
    cfg.save_to_path(&path).expect("save");
    let loaded = SidebarConfig::load_from_path(&path);
    assert_eq!(loaded.settings.panel_width_dip, 512);
}

#[test]
fn adblock_matches_domains_and_respects_whitelist() {
    let engine = AdBlockEngine::new();
    assert!(engine.should_block(
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
        "https://example.com",
        true,
        &[]
    ));
    assert!(engine.should_block(
        "https://www.youtube.com/pagead/viewthroughconversion",
        "https://www.youtube.com/watch?v=1",
        true,
        &[]
    ));
    assert!(!engine.should_block(
        "https://rr2---sn.googlevideo.com/videoplayback",
        "https://www.youtube.com/watch?v=1",
        true,
        &[]
    ));
    assert!(!engine.should_block(
        "https://doubleclick.net/ad",
        "https://www.example.com/page",
        true,
        &["example.com".to_string()]
    ));
    assert!(is_whitelisted("https://sub.example.com/x", &["example.com".into()]));
    engine.record_blocked("tab-1");
    assert_eq!(engine.total_blocked(), 1);
    assert_eq!(engine.tab_blocked("tab-1"), 1);
    engine.reset_tab("tab-1");
    assert_eq!(engine.tab_blocked("tab-1"), 0);
}

#[test]
fn vault_csv_and_domain_matching() {
    let csv = "\u{FEFF}name,url,username,password,note\r\n\
               GitHub,https://github.com/login,dev@example.com,\"p@ss,w\"\"ord\",token\r\n\
               Google,https://accounts.google.com,user@gmail.com,secret,\r\n";
    let entries = parse_password_csv(csv);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].password, "p@ss,w\"ord");
    assert_eq!(registrable_domain("sub.example.co.uk"), "example.co.uk");

    let yt_matches = find_matches_for_url(&entries, "https://www.youtube.com/account");
    assert_eq!(yt_matches.len(), 1);
    assert_eq!(yt_matches[0].username, "user@gmail.com");

    let dir = tempdir().expect("tempdir");
    let path = dir.path().join("vault.dat");
    save_encrypted(&path, &entries, &XorCipher).expect("save encrypted");
    let restored: Vec<PasswordEntry> =
        load_encrypted(&path, &XorCipher).expect("load encrypted");
    assert_eq!(restored.len(), 2);
    assert_eq!(restored[0].username, "dev@example.com");
}

proptest! {
    #[test]
    fn normalize_url_never_panics(s in ".*") {
        let out = normalize_http_url(&s);
        if !out.is_empty() {
            let lower = out.to_ascii_lowercase();
            prop_assert!(lower.starts_with("http://") || lower.starts_with("https://"));
        }
    }

    #[test]
    fn extract_host_never_panics(s in ".*") {
        let _ = extract_host_and_path(&s);
    }
}

//! Configuration schema, normalization, atomic persistence, and import/export.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::presets::default_items;

/// Item category stored in the sidebar tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SidebarItemKind {
    #[default]
    Shortcut,
    Folder,
}

/// Application preferences persisted in `config.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: String,
    pub backdrop: String,
    pub panel_width_dip: i32,
    pub is_pinned: bool,
    pub auto_hide_on_blur: bool,
    pub yield_to_fullscreen: bool,
    pub max_alive_pages: usize,
    pub start_with_windows: bool,
    pub enable_autofill_banner: bool,
    pub global_zoom_factor: f64,
    pub enable_adblocker: bool,
    pub adblock_whitelist: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            backdrop: "acrylic".to_string(),
            panel_width_dip: 440,
            is_pinned: false,
            auto_hide_on_blur: true,
            yield_to_fullscreen: true,
            max_alive_pages: 5,
            start_with_windows: false,
            enable_autofill_banner: true,
            global_zoom_factor: 1.0,
            enable_adblocker: true,
            adblock_whitelist: Vec::new(),
        }
    }
}

/// A shortcut or folder in the sidebar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarItem {
    pub id: String,
    #[serde(rename = "type")]
    pub item_type: SidebarItemKind,
    pub title: String,
    pub url: String,
    pub color: String,
    pub expanded: bool,
    pub mobile_view: bool,
    pub muted: bool,
    pub zoom_factor: f64,
    pub is_system_pinned: bool,
    pub is_local_html: bool,
    pub local_file_path: String,
    pub children: Vec<SidebarItem>,
}

impl Default for SidebarItem {
    fn default() -> Self {
        Self {
            id: new_id("sc"),
            item_type: SidebarItemKind::Shortcut,
            title: String::new(),
            url: String::new(),
            color: "#3B82F6".to_string(),
            expanded: false,
            mobile_view: false,
            muted: false,
            zoom_factor: 1.0,
            is_system_pinned: false,
            is_local_html: false,
            local_file_path: String::new(),
            children: Vec::new(),
        }
    }
}

impl SidebarItem {
    /// Creates a standard web shortcut.
    pub fn shortcut(id: &str, title: &str, url: &str, mobile_view: bool) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            url: url.to_string(),
            mobile_view,
            ..Self::default()
        }
    }

    /// Creates a collapsible folder.
    pub fn folder(id: &str, title: &str, color: &str) -> Self {
        Self {
            id: id.to_string(),
            item_type: SidebarItemKind::Folder,
            title: title.to_string(),
            color: color.to_string(),
            ..Self::default()
        }
    }
}

/// Root configuration document stored on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarConfig {
    pub schema_version: u32,
    pub active_shortcut_id: String,
    pub settings: AppSettings,
    pub items: Vec<SidebarItem>,
}

impl Default for SidebarConfig {
    fn default() -> Self {
        Self {
            schema_version: 2,
            active_shortcut_id: "gemini".to_string(),
            settings: AppSettings::default(),
            items: default_items(),
        }
    }
}

/// JSON export bundle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportBundle {
    pub format: String,
    pub schema_version: u32,
    pub exported_at_unix: u64,
    pub active_shortcut_id: String,
    pub settings: AppSettings,
    pub items: Vec<SidebarItem>,
}

/// Generates a short deterministic-free identifier prefixed with `prefix`.
pub fn new_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{prefix}-{:08x}", (nanos ^ (nanos >> 32)) as u32)
}

/// Normalizes a user-supplied URL into an `http://` or `https://` URL.
///
/// ```
/// use rightsidebar_core::config::normalize_http_url;
/// assert_eq!(normalize_http_url("github.com"), "https://github.com");
/// assert_eq!(normalize_http_url("javascript:alert(1)"), "");
/// ```
pub fn normalize_http_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower_raw = trimmed.to_ascii_lowercase();
    if lower_raw.starts_with("javascript:")
        || lower_raw.starts_with("data:")
        || lower_raw.starts_with("vbscript:")
        || lower_raw.starts_with("file:")
    {
        return String::new();
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let lower = candidate.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let rest = lower
            .split_once("://")
            .map(|(_, r)| r)
            .unwrap_or("");
        let host = rest.split('/').next().unwrap_or("");
        if !host.is_empty() && !host.contains(' ') {
            return candidate;
        }
    }
    String::new()
}

/// Clamps settings and ensures the pinned top AI shortcut always exists.
pub fn normalize_config(cfg: &mut SidebarConfig) {
    cfg.settings.panel_width_dip = cfg.settings.panel_width_dip.clamp(320, 820);
    cfg.settings.max_alive_pages = cfg.settings.max_alive_pages.clamp(2, 10);
    if !matches!(cfg.settings.theme.as_str(), "system" | "light" | "dark") {
        cfg.settings.theme = "dark".to_string();
    }
    if !matches!(
        cfg.settings.backdrop.as_str(),
        "acrylic" | "mica" | "mica_alt" | "solid"
    ) {
        cfg.settings.backdrop = "acrylic".to_string();
    }
    if !cfg.settings.global_zoom_factor.is_finite() || cfg.settings.global_zoom_factor <= 0.0 {
        cfg.settings.global_zoom_factor = 1.0;
    } else {
        cfg.settings.global_zoom_factor =
            (cfg.settings.global_zoom_factor.clamp(0.5, 2.0) * 100.0).round() / 100.0;
    }

    if cfg.items.is_empty() {
        cfg.items = default_items();
    }
    if let Some(pos) = cfg.items.iter().position(|x| x.id == "gemini" || x.is_system_pinned) {
        let mut pin = cfg.items.remove(pos);
        pin.id = "gemini".to_string();
        pin.item_type = SidebarItemKind::Shortcut;
        pin.is_system_pinned = true;
        if normalize_http_url(&pin.url).is_empty() {
            pin.url = "https://gemini.google.com/app".to_string();
        }
        cfg.items.insert(0, pin);
    } else {
        cfg.items.insert(0, default_items().remove(0));
    }

    for item in &mut cfg.items {
        clamp_item(item);
        for child in &mut item.children {
            clamp_item(child);
        }
    }

    if cfg.find_shortcut(&cfg.active_shortcut_id).is_none() {
        cfg.active_shortcut_id = "gemini".to_string();
    }
}

fn clamp_item(item: &mut SidebarItem) {
    if !item.zoom_factor.is_finite() || !(0.5..=2.0).contains(&item.zoom_factor) {
        item.zoom_factor = 1.0;
    }
}

impl SidebarConfig {
    /// Loads config from disk, falling back to clean defaults on missing/corrupt files.
    pub fn load_from_path(path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(path) {
            let trimmed = raw.strip_prefix('\u{FEFF}').unwrap_or(&raw);
            if let Ok(mut parsed) = serde_json::from_str::<Self>(trimmed) {
                normalize_config(&mut parsed);
                return parsed;
            }
        }
        let mut fresh = Self::default();
        normalize_config(&mut fresh);
        fresh
    }

    /// Saves config atomically via a temporary sibling file.
    pub fn save_to_path(&mut self, path: &Path) -> io::Result<()> {
        normalize_config(self);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }

    /// Finds a shortcut by ID at root or inside any folder.
    pub fn find_shortcut(&self, id: &str) -> Option<&SidebarItem> {
        for item in &self.items {
            if item.item_type == SidebarItemKind::Shortcut && item.id == id {
                return Some(item);
            }
            if item.item_type == SidebarItemKind::Folder {
                if let Some(child) = item.children.iter().find(|c| c.id == id) {
                    return Some(child);
                }
            }
        }
        None
    }

    /// Finds a mutable shortcut by ID at root or inside any folder.
    pub fn find_shortcut_mut(&mut self, id: &str) -> Option<&mut SidebarItem> {
        for item in &mut self.items {
            if item.item_type == SidebarItemKind::Shortcut && item.id == id {
                return Some(item);
            }
            if item.item_type == SidebarItemKind::Folder {
                if let Some(child) = item.children.iter_mut().find(|c| c.id == id) {
                    return Some(child);
                }
            }
        }
        None
    }

    /// Returns all shortcuts flattened in display order.
    pub fn flatten_shortcuts(&self) -> Vec<&SidebarItem> {
        let mut out = Vec::new();
        for item in &self.items {
            if item.item_type == SidebarItemKind::Shortcut {
                out.push(item);
            } else {
                out.extend(item.children.iter());
            }
        }
        out
    }

    /// Moves a root item by `delta`, keeping the pinned top shortcut locked at index 0.
    pub fn move_root_item(&mut self, id: &str, delta: isize) -> bool {
        let Some(idx) = self.items.iter().position(|x| x.id == id) else {
            return false;
        };
        if self.items[idx].is_system_pinned || self.items[idx].id == "gemini" {
            return false;
        }
        let min_idx = usize::from(self.items.first().is_some_and(|x| x.is_system_pinned));
        let max_idx = self.items.len().saturating_sub(1);
        let target = (idx as isize + delta).clamp(min_idx as isize, max_idx as isize) as usize;
        if target == idx {
            return false;
        }
        let item = self.items.remove(idx);
        self.items.insert(target, item);
        true
    }

    /// Deletes a shortcut or folder by ID (pinned top item cannot be deleted).
    pub fn delete_item(&mut self, id: &str) -> bool {
        if id == "gemini" {
            return false;
        }
        if let Some(pos) = self.items.iter().position(|x| x.id == id && !x.is_system_pinned) {
            self.items.remove(pos);
            return true;
        }
        for folder in self.items.iter_mut().filter(|x| x.item_type == SidebarItemKind::Folder) {
            if let Some(pos) = folder.children.iter().position(|c| c.id == id) {
                folder.children.remove(pos);
                return true;
            }
        }
        false
    }

    /// Exports shortcuts as a JSON bundle string.
    pub fn export_json(&self) -> Result<String, serde_json::Error> {
        let bundle = ExportBundle {
            format: "RightSidebarExport".to_string(),
            schema_version: self.schema_version,
            exported_at_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            active_shortcut_id: self.active_shortcut_id.clone(),
            settings: self.settings.clone(),
            items: self.items.clone(),
        };
        serde_json::to_string_pretty(&bundle)
    }

    /// Exports shortcuts as Netscape Bookmarks HTML compatible with Edge/Chrome.
    pub fn export_netscape_html(&self) -> String {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut s = String::from(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
             <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
             <TITLE>RightSidebar Bookmarks</TITLE>\n<H1>RightSidebar</H1>\n<DL><p>\n",
        );
        for item in &self.items {
            if item.item_type == SidebarItemKind::Folder {
                s.push_str(&format!(
                    "    <DT><H3 ADD_DATE=\"{ts}\">{}</H3>\n    <DL><p>\n",
                    html_escape(&item.title)
                ));
                for c in &item.children {
                    s.push_str(&format!(
                        "        <DT><A HREF=\"{}\" ADD_DATE=\"{ts}\">{}</A>\n",
                        html_escape(&c.url),
                        html_escape(&c.title)
                    ));
                }
                s.push_str("    </DL><p>\n");
            } else {
                s.push_str(&format!(
                    "    <DT><A HREF=\"{}\" ADD_DATE=\"{ts}\">{}</A>\n",
                    html_escape(&item.url),
                    html_escape(&item.title)
                ));
            }
        }
        s.push_str("</DL><p>\n");
        s
    }

    /// Exports shortcuts as UTF-8 BOM CSV.
    pub fn export_csv(&self) -> String {
        let mut s = String::from("\u{FEFF}Folder,Title,URL,MobileView\n");
        for item in &self.items {
            if item.item_type == SidebarItemKind::Folder {
                for c in &item.children {
                    s.push_str(&format!(
                        "{},{},{},{}\n",
                        csv_escape(&item.title),
                        csv_escape(&c.title),
                        csv_escape(&c.url),
                        c.mobile_view
                    ));
                }
            } else {
                s.push_str(&format!(
                    ",{},{},{}\n",
                    csv_escape(&item.title),
                    csv_escape(&item.url),
                    item.mobile_view
                ));
            }
        }
        s
    }

    /// Merges or replaces items from a JSON export bundle. Returns `(shortcuts_added, folders_added)`.
    pub fn import_json(&mut self, raw: &str, replace: bool) -> Result<(usize, usize), String> {
        let incoming = serde_json::from_str::<ExportBundle>(raw)
            .map(|b| b.items)
            .or_else(|_| serde_json::from_str::<SidebarConfig>(raw).map(|c| c.items))
            .map_err(|e| format!("Invalid JSON backup: {e}"))?;
        if incoming.is_empty() {
            return Err("Backup file contains no shortcuts".to_string());
        }
        if replace {
            let mut folders = 0;
            let mut added = 0;
            for it in &incoming {
                if it.item_type == SidebarItemKind::Folder {
                    folders += 1;
                    added += it.children.len();
                } else if !it.is_system_pinned && it.id != "gemini" {
                    added += 1;
                }
            }
            self.items = incoming;
            normalize_config(self);
            return Ok((added, folders));
        }
        let mut seen: HashSet<String> = self
            .flatten_shortcuts()
            .into_iter()
            .map(|s| s.url.trim().trim_end_matches('/').to_ascii_lowercase())
            .collect();
        let mut added = 0;
        let mut folders = 0;
        for item in incoming {
            if item.item_type == SidebarItemKind::Folder {
                let target_idx = self.items.iter().position(|x| {
                    x.item_type == SidebarItemKind::Folder
                        && x.title.eq_ignore_ascii_case(&item.title)
                });
                let idx = match target_idx {
                    Some(i) => i,
                    None => {
                        folders += 1;
                        self.items.push(SidebarItem::folder(&item.id, &item.title, &item.color));
                        self.items.len() - 1
                    }
                };
                for c in item.children {
                    let key = c.url.trim().trim_end_matches('/').to_ascii_lowercase();
                    if !key.is_empty() && seen.insert(key) {
                        self.items[idx].children.push(c);
                        added += 1;
                    }
                }
            } else if !item.is_system_pinned && item.id != "gemini" {
                let key = item.url.trim().trim_end_matches('/').to_ascii_lowercase();
                if !key.is_empty() && seen.insert(key) {
                    self.items.push(item);
                    added += 1;
                }
            }
        }
        normalize_config(self);
        Ok((added, folders))
    }
}

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn csv_escape(input: &str) -> String {
    if input.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", input.replace('"', "\"\""))
    } else {
        input.to_string()
    }
}

//! Default sidebar items and catalog presets.
//!
//! All defaults are universal, neutral open-source entries with no personal
//! workspaces or pre-configured user accounts.

use crate::config::{SidebarItem, SidebarItemKind};

/// A quick-add catalog entry shown in the add-shortcut dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogPreset {
    pub title: &'static str,
    pub url: &'static str,
    pub category: &'static str,
    pub subtitle: &'static str,
    pub mobile_view: bool,
}

/// Returns the clean default sidebar items for a fresh installation.
///
/// ```
/// use rightsidebar_core::presets::default_items;
/// let items = default_items();
/// assert_eq!(items[0].id, "gemini");
/// assert!(items[0].is_system_pinned);
/// ```
pub fn default_items() -> Vec<SidebarItem> {
    vec![
        SidebarItem {
            id: "gemini".to_string(),
            item_type: SidebarItemKind::Shortcut,
            title: "Gemini".to_string(),
            url: "https://gemini.google.com/app".to_string(),
            color: "#3B82F6".to_string(),
            expanded: false,
            mobile_view: false,
            muted: false,
            zoom_factor: 1.0,
            is_system_pinned: true,
            is_local_html: false,
            local_file_path: String::new(),
            children: Vec::new(),
        },
        SidebarItem::shortcut("preset-chatgpt", "ChatGPT", "https://chatgpt.com", false),
        SidebarItem::shortcut("preset-youtube", "YouTube", "https://www.youtube.com", true),
        SidebarItem {
            id: "folder-utilities".to_string(),
            item_type: SidebarItemKind::Folder,
            title: "Utilities".to_string(),
            url: String::new(),
            color: "#525252".to_string(),
            expanded: false,
            mobile_view: false,
            muted: false,
            zoom_factor: 1.0,
            is_system_pinned: false,
            is_local_html: false,
            local_file_path: String::new(),
            children: vec![
                SidebarItem::shortcut(
                    "preset-translate",
                    "Google Translate",
                    "https://translate.google.com",
                    true,
                ),
                SidebarItem::shortcut(
                    "preset-wikipedia",
                    "Wikipedia",
                    "https://en.m.wikipedia.org",
                    true,
                ),
            ],
        },
    ]
}

/// Neutral folder swatch colors aligned with the graphite palette.
pub const FOLDER_COLORS: &[&str] = &[
    "#3B82F6",
    "#0EA5E9",
    "#14B8A6",
    "#22C55E",
    "#EAB308",
    "#F97316",
    "#EF4444",
    "#64748B",
];

/// Returns curated web app presets grouped by category.
pub fn catalog_presets() -> &'static [CatalogPreset] {
    &[
        // AI & Research
        CatalogPreset { title: "Gemini", url: "https://gemini.google.com/app", category: "AI & Research", subtitle: "Google Gemini assistant", mobile_view: false },
        CatalogPreset { title: "ChatGPT", url: "https://chatgpt.com", category: "AI & Research", subtitle: "OpenAI assistant", mobile_view: false },
        CatalogPreset { title: "Claude", url: "https://claude.ai", category: "AI & Research", subtitle: "Anthropic assistant", mobile_view: false },
        CatalogPreset { title: "Perplexity", url: "https://www.perplexity.ai", category: "AI & Research", subtitle: "Search with citations", mobile_view: true },
        CatalogPreset { title: "NotebookLM", url: "https://notebooklm.google.com", category: "AI & Research", subtitle: "Document research", mobile_view: false },
        CatalogPreset { title: "Google Scholar", url: "https://scholar.google.com", category: "AI & Research", subtitle: "Academic search", mobile_view: true },
        CatalogPreset { title: "arXiv", url: "https://arxiv.org", category: "AI & Research", subtitle: "Open preprints", mobile_view: true },

        // Developer
        CatalogPreset { title: "GitHub", url: "https://github.com", category: "Developer", subtitle: "Repositories and pull requests", mobile_view: true },
        CatalogPreset { title: "MDN Web Docs", url: "https://developer.mozilla.org", category: "Developer", subtitle: "Web platform reference", mobile_view: true },
        CatalogPreset { title: "DevDocs", url: "https://devdocs.io", category: "Developer", subtitle: "Fast API docs", mobile_view: true },
        CatalogPreset { title: "Stack Overflow", url: "https://stackoverflow.com", category: "Developer", subtitle: "Programming Q&A", mobile_view: true },
        CatalogPreset { title: "Regex101", url: "https://regex101.com", category: "Developer", subtitle: "Regex tester", mobile_view: false },
        CatalogPreset { title: "Desmos", url: "https://www.desmos.com/calculator", category: "Developer", subtitle: "Graphing calculator", mobile_view: false },

        // Google Workspace
        CatalogPreset { title: "Gmail", url: "https://mail.google.com/mail/u/0/#inbox", category: "Workspace", subtitle: "Inbox and quick replies", mobile_view: true },
        CatalogPreset { title: "Google Drive", url: "https://drive.google.com/drive/my-drive", category: "Workspace", subtitle: "Cloud files", mobile_view: false },
        CatalogPreset { title: "Google Calendar", url: "https://calendar.google.com/calendar/u/0/r", category: "Workspace", subtitle: "Schedule and events", mobile_view: true },
        CatalogPreset { title: "Google Keep", url: "https://keep.google.com", category: "Workspace", subtitle: "Quick notes", mobile_view: true },
        CatalogPreset { title: "Google Tasks", url: "https://tasks.google.com/embed/?origin=https://calendar.google.com&fullWidth=1", category: "Workspace", subtitle: "Task list", mobile_view: true },
        CatalogPreset { title: "Notion", url: "https://www.notion.so", category: "Workspace", subtitle: "Notes and wiki", mobile_view: true },

        // Reference
        CatalogPreset { title: "Google Translate", url: "https://translate.google.com", category: "Reference", subtitle: "Translation", mobile_view: true },
        CatalogPreset { title: "DeepL", url: "https://www.deepl.com/translator", category: "Reference", subtitle: "Document translation", mobile_view: true },
        CatalogPreset { title: "Wikipedia", url: "https://en.m.wikipedia.org", category: "Reference", subtitle: "Encyclopedia", mobile_view: true },
        CatalogPreset { title: "Cambridge Dictionary", url: "https://dictionary.cambridge.org", category: "Reference", subtitle: "English dictionary", mobile_view: true },
        CatalogPreset { title: "WolframAlpha", url: "https://www.wolframalpha.com", category: "Reference", subtitle: "Computational knowledge", mobile_view: true },

        // Media & Chat
        CatalogPreset { title: "YouTube", url: "https://www.youtube.com", category: "Media", subtitle: "Video and lectures", mobile_view: true },
        CatalogPreset { title: "Spotify", url: "https://open.spotify.com", category: "Media", subtitle: "Audio playback", mobile_view: true },
        CatalogPreset { title: "WhatsApp", url: "https://web.whatsapp.com", category: "Media", subtitle: "Messaging", mobile_view: false },
        CatalogPreset { title: "Telegram Web", url: "https://web.telegram.org", category: "Media", subtitle: "Messaging", mobile_view: true },
        CatalogPreset { title: "Discord", url: "https://discord.com/app", category: "Media", subtitle: "Team channels", mobile_view: false },
    ]
}

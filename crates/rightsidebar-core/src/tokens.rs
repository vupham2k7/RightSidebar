//! Semantic design tokens for the anodized graphite interface.
//!
//! Every token is named for its role, not its hue. One typeface, three sizes,
//! weights 400 and 500 only, neutral graphite ramp with a single accent.

/// A complete theme palette keyed by semantic role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeTokens {
    pub surface_canvas: &'static str,
    pub surface_rail: &'static str,
    pub surface_panel: &'static str,
    pub surface_raised: &'static str,
    pub ink_primary: &'static str,
    pub ink_secondary: &'static str,
    pub ink_muted: &'static str,
    pub border_hairline: &'static str,
    pub action_primary_bg: &'static str,
    pub action_primary_ink: &'static str,
    pub accent_primary: &'static str,
    pub state_hover: &'static str,
    pub state_active: &'static str,
    pub state_focus_ring: &'static str,
    pub status_positive: &'static str,
    pub status_danger: &'static str,
}

/// Dark anodized graphite palette.
pub const DARK: ThemeTokens = ThemeTokens {
    surface_canvas: "#141415",
    surface_rail: "#0F0F10",
    surface_panel: "#19191B",
    surface_raised: "#232325",
    ink_primary: "#EDEDED",
    ink_secondary: "#A1A1A6",
    ink_muted: "#85858B",
    border_hairline: "rgba(237, 237, 237, 0.08)",
    action_primary_bg: "#EDEDED",
    action_primary_ink: "#0F0F10",
    accent_primary: "#3B82F6",
    state_hover: "rgba(237, 237, 237, 0.06)",
    state_active: "rgba(237, 237, 237, 0.10)",
    state_focus_ring: "#3B82F6",
    status_positive: "#4CC38A",
    status_danger: "#E5484D",
};

/// Light graphite palette.
pub const LIGHT: ThemeTokens = ThemeTokens {
    surface_canvas: "#FAFAFA",
    surface_rail: "#F4F4F5",
    surface_panel: "#FFFFFF",
    surface_raised: "#F4F4F5",
    ink_primary: "#171717",
    ink_secondary: "#525252",
    ink_muted: "#737373",
    border_hairline: "rgba(23, 23, 23, 0.08)",
    action_primary_bg: "#171717",
    action_primary_ink: "#FAFAFA",
    accent_primary: "#2563EB",
    state_hover: "rgba(23, 23, 23, 0.05)",
    state_active: "rgba(23, 23, 23, 0.09)",
    state_focus_ring: "#2563EB",
    status_positive: "#16A34A",
    status_danger: "#DC2626",
};

/// Renders a CSS custom-property block for the selected theme.
///
/// ```
/// use rightsidebar_core::tokens::css_vars;
/// let css = css_vars(true);
/// assert!(css.contains("--surface-canvas: #141415;"));
/// ```
pub fn css_vars(dark: bool) -> String {
    let t = if dark { DARK } else { LIGHT };
    format!(
        "--surface-canvas: {};\n\
         --surface-rail: {};\n\
         --surface-panel: {};\n\
         --surface-raised: {};\n\
         --ink-primary: {};\n\
         --ink-secondary: {};\n\
         --ink-muted: {};\n\
         --border-hairline: {};\n\
         --action-primary-bg: {};\n\
         --action-primary-ink: {};\n\
         --accent-primary: {};\n\
         --state-hover: {};\n\
         --state-active: {};\n\
         --state-focus-ring: {};\n\
         --status-positive: {};\n\
         --status-danger: {};",
        t.surface_canvas,
        t.surface_rail,
        t.surface_panel,
        t.surface_raised,
        t.ink_primary,
        t.ink_secondary,
        t.ink_muted,
        t.border_hairline,
        t.action_primary_bg,
        t.action_primary_ink,
        t.accent_primary,
        t.state_hover,
        t.state_active,
        t.state_focus_ring,
        t.status_positive,
        t.status_danger,
    )
}

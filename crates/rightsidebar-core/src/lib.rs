//! Core logic for RightSidebar.
//!
//! This crate is 100% safe Rust (`#![forbid(unsafe_code)]`) and provides
//! configuration storage, export/import, domain-based ad blocking, RFC-4180
//! password CSV parsing, default presets, and semantic design tokens.

#![forbid(unsafe_code)]

pub mod adblock;
pub mod config;
pub mod presets;
pub mod tokens;
pub mod vault;

pub use adblock::AdBlockEngine;
pub use config::{AppSettings, SidebarConfig, SidebarItem, SidebarItemKind};
pub use vault::{PasswordEntry, VaultCipher, VaultError};

// Each child module knows how to prepare one particular generated file.
pub mod initial_migration;
pub mod manifest;
pub mod page_controller;
pub mod page_view;
pub mod plugin_class;

use std::path::PathBuf;

/// One file that the generator plans to create.
pub struct GeneratedFile {
    /// Where the generated file should be written.
    pub path: PathBuf,
    /// The text that should be written into that path.
    pub contents: String,
}

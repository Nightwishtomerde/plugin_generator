// The plugin name is available to place in the migration's comment.
use crate::config::PluginConfig;
// The shared writer expects each module to return this struct.
use crate::file_generators::GeneratedFile;
// Render the migration source from its MiniJinja template.
use crate::templates;
use std::error::Error;
use std::path::Path;

/// Prepare the first database migration for a new plugin.
pub fn generate(
    config: &PluginConfig,
    plugin_root: &Path,
) -> Result<GeneratedFile, Box<dyn Error>> {
    // Initial migrations live in the plugin's `migrations` folder.
    let path = plugin_root.join("migrations/01_initial.php");

    // The template contains the empty `up` and `down` methods.
    let contents = templates::render("initial_migration", config)?;

    // Return the file details; the shared generator handles disk writing.
    Ok(GeneratedFile { path, contents })
}

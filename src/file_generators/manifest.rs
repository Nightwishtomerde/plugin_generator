// The settings answer what values should go into the manifest.
use crate::config::PluginConfig;
// `GeneratedFile` pairs the destination path with the rendered text.
use crate::file_generators::GeneratedFile;
// MiniJinja turns the template and settings into the final file contents.
use crate::templates;
use std::error::Error;
// `Path` lets this function accept a folder without taking ownership of it.
use std::path::Path;

/// Prepare `plugin.manifest` and return it without writing it to disk yet.
pub fn generate(
    config: &PluginConfig,
    plugin_root: &Path,
) -> Result<GeneratedFile, Box<dyn Error>> {
    // Build the path to the manifest inside the plugin's folder.
    let path = plugin_root.join("plugin.manifest");

    // Render the template, replacing its variables with plugin settings.
    let contents = templates::render("manifest", config)?;

    // Return both pieces so the shared generator can write the file later.
    Ok(GeneratedFile { path, contents })
}

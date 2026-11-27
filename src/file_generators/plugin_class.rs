// These settings provide the class name and description used in the PHP file.
use crate::config::PluginConfig;
// Store the destination and contents together for the shared writer.
use crate::file_generators::GeneratedFile;
// Use MiniJinja to fill in the PHP class template.
use crate::templates;
use std::error::Error;
use std::path::Path;

/// Prepare the main PHP class file for the plugin.
pub fn generate(
    config: &PluginConfig,
    plugin_root: &Path,
) -> Result<GeneratedFile, Box<dyn Error>> {
    // Stud.IP plugin class files conventionally end in `.class.php`.
    let file_name = format!("{}.class.php", config.name);

    // Put that file directly inside the plugin folder.
    let path = plugin_root.join(file_name);

    // Render the PHP class template with this plugin's settings.
    let contents = templates::render("plugin_class", config)?;

    // Pass the prepared file back to the shared generator.
    Ok(GeneratedFile { path, contents })
}

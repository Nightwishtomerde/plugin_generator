// The controller template can use the same settings as other plugin templates.
use crate::config::PluginConfig;
// This is the common return type used by all file-generating modules.
use crate::file_generators::GeneratedFile;
// MiniJinja fills in the controller template.
use crate::templates;
use std::error::Error;
use std::path::Path;

/// Prepare the controller that handles the plugin's optional page.
pub fn generate(
    config: &PluginConfig,
    plugin_root: &Path,
) -> Result<GeneratedFile, Box<dyn Error>> {
    // Stud.IP's Trails dispatcher looks for controllers in this folder.
    let path = plugin_root.join("controllers/page.php");

    // Render the controller PHP source.
    let contents = templates::render("controller", config)?;

    // Return the file without writing it yet.
    Ok(GeneratedFile { path, contents })
}

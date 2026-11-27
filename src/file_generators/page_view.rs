// The plugin settings provide the name displayed in the view.
use crate::config::PluginConfig;
// Return the path and text in the common type used by the writer.
use crate::file_generators::GeneratedFile;
// MiniJinja inserts the plugin name into the view template.
use crate::templates;
use std::error::Error;
use std::path::Path;

/// Prepare the `index` view used by the page controller.
pub fn generate(
    config: &PluginConfig,
    plugin_root: &Path,
) -> Result<GeneratedFile, Box<dyn Error>> {
    // Trails looks for a controller's views under `views/<controller>/<action>.php`.
    let path = plugin_root.join("views/page/index.php");

    // Render the view with the plugin's name.
    let contents = templates::render("page_view", config)?;

    // Return the file so the shared generator can write it.
    Ok(GeneratedFile { path, contents })
}

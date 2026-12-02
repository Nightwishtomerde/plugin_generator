use crate::config::PluginConfig;
use minijinja::{Environment, context};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// Return the external file name used for a template key.
fn template_file_name(template_name: &str) -> Result<&'static str, Box<dyn Error>> {
    let file_name = match template_name {
        "manifest" => "manifest.j2",
        "plugin_class" => "plugin_class.php.j2",
        "controller" => "controller.php.j2",
        "page_view" => "page_view.php.j2",
        "initial_migration" => "initial_migration.php.j2",
        _ => return Err(format!("Unknown template: {template_name}").into()),
    };

    Ok(file_name)
}

/// Read and render one external template using the values in `PluginConfig`.
///
/// The returned `String` is the final text written into a generated file.
pub fn render(template_name: &str, config: &PluginConfig) -> Result<String, Box<dyn Error>> {
    // Find the template's filename, then build its full path in the external folder.
    let file_name = template_file_name(template_name)?;
    let template_path: PathBuf = config.template_folder.join(file_name);

    // Read the template at runtime. Unlike include_str!, this does not embed it in the binary.
    let template_source = fs::read_to_string(&template_path).map_err(|error| {
        format!(
            "Could not read template '{}': {error}",
            template_path.display()
        )
    })?;

    // MiniJinja's Environment parses and renders the text that was read from disk.
    let mut env = Environment::new();
    let syntax = env
        .syntax()
        .to_builder()
        .trim_blocks(true)
        .lstrip_blocks(true)
        .build()?;
    env.set_syntax(syntax);
    env.add_template(template_name, &template_source)?;

    // Find the requested template by name, e.g. "manifest" or "plugin_class".
    let template = env.get_template(template_name)?;

    // `context!` makes Rust values available as template variables such as {{ name }}.
    // `as_str()` borrows each String as text instead of moving it out of `config`.
    Ok(template.render(context! {
        name => config.name.as_str(),
        description => config.description.as_str(),
        origin => config.origin.as_str(),
        min_studip_version => config.min_studip_version.as_deref(),
        max_studip_version => config.max_studip_version.as_deref(),
        plugin_type => config.plugin_type.php_interface(),
        is_autoloader => config.is_autoloader,
        is_bindtextdomain => config.is_bindtextdomain,
        with_page => config.with_page,
        
    })?)
}

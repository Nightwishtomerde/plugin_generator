use std::path::PathBuf;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UserDefaults {
    pub origin: Option<String>,
    pub output: Option<PathBuf>,
    pub min_version: Option<String>,
    pub max_version: Option<String>,
}




/// Stud.IP plugin interface selected by the developer.
#[derive(Debug, Clone, Copy)]
pub enum PluginType {
    /// A system plugin is loaded as a global system extension.
    SystemPlugin,
    /// A standard plugin uses Stud.IP's standard plugin interface.
    StandardPlugin,
}

impl PluginType {
    /// Convert the command-line spelling into one of our known plugin types.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "system" | "systemplugin" => Some(Self::SystemPlugin),
            "standard" | "standardplugin" => Some(Self::StandardPlugin),
            _ => None,
        }
    }

    /// Return the exact interface name that should appear in PHP code.
    pub fn php_interface(self) -> &'static str {
        match self {
            Self::SystemPlugin => "SystemPlugin",
            Self::StandardPlugin => "StandardPlugin",
        }
    }
}

/// Holds all the answers needed to create one plugin.
#[derive(Debug)]
pub struct PluginConfig {
    /// The PHP class name and the new plugin folder name.
    pub name: String,
    /// A short description written into the generated PHP class.
    pub description: String,
    /// The plugin author or organization written into the manifest.
    pub origin: String,
    /// Optional minimum Stud.IP version supported by the plugin.
    pub min_studip_version: Option<String>,
    /// Optional maximum Stud.IP version supported by the plugin.
    pub max_studip_version: Option<String>,
    /// Which Stud.IP plugin interface the generated class implements.
    pub plugin_type: PluginType,
    /// `true` means create a controller and its `index` view.
    pub with_page: bool,
    /// `true` means create the initial database migration file.
    pub with_migration: bool,
    /// The folder under which the plugin folder will be created.
    pub output: PathBuf,
    /// Folder containing the editable MiniJinja template files.
    pub template_folder: PathBuf,
    /// `true` means show the plan but do not write any files.
    pub dry_run: bool,

    //new
    /// Should add an StudipAutoloader to the generated plugin class.
    pub is_autoloader: bool,
    /// Should add an bindtextdomain to the generated plugin class.
    pub is_bindtextdomain: bool,
}

impl PluginConfig {
    /// Checks that the name is a valid plugin class name.
    ///
    /// Project rules (stricter than PHP itself):
    /// - The first character must be an ASCII letter (a leading `_` is not allowed).
    /// - The remaining characters can be ASCII letters, digits, or `_`.
    pub fn is_valid_php_identifier(name: &str) -> bool {
        // Turn the string into an iterator over its characters.
        let mut characters = name.chars();

        // The first character is required. `let ... else` returns early if missing.
        let Some(first_character) = characters.next() else {
            return false;
        };

        // A leading digit or underscore is rejected by project rule.
        let first_character_is_valid = first_character.is_ascii_alphabetic();

        // `all` checks every remaining character and is true only if each one is allowed.
        let other_characters_are_valid =
            characters.all(|character| character.is_ascii_alphanumeric() || character == '_');

        // The full name is valid only when both checks passed.
        first_character_is_valid && other_characters_are_valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_identifiers() {
        assert!(PluginConfig::is_valid_php_identifier("MyPlugin"));
        assert!(PluginConfig::is_valid_php_identifier("_MyPlugin"));
        assert!(PluginConfig::is_valid_php_identifier("Plugin2"));
        assert!(PluginConfig::is_valid_php_identifier("my_plugin"));
    }

    #[test]
    fn rejects_invalid_identifiers() {
        assert!(!PluginConfig::is_valid_php_identifier(""));
        assert!(!PluginConfig::is_valid_php_identifier("2Plugin"));
        assert!(!PluginConfig::is_valid_php_identifier("my-plugin"));
        assert!(!PluginConfig::is_valid_php_identifier("my plugin"));
        assert!(!PluginConfig::is_valid_php_identifier("Größe"));
    }
}

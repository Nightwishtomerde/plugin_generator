use crate::config::{PluginConfig, PluginType, UserDefaults};
use inquire::{Confirm, MultiSelect, Select, Text};
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum YesNoChoice {
    Yes,
    No,
}

impl std::fmt::Display for YesNoChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Yes => "Yes",
            Self::No => "No",
        })
    }
}
fn ask_yes_no(question: &str) -> Result<bool, Box<dyn Error>> {
    let choice = Select::new(question, vec![YesNoChoice::Yes, YesNoChoice::No])
        .with_starting_cursor(0)
        .prompt()?;

    Ok(matches!(choice, YesNoChoice::Yes))
}

fn load_user_defaults() -> Result<UserDefaults, Box<dyn Error>> {
    let path = env::current_exe()?
        .parent()
        .ok_or("Cannot determine executable directory")?
        .join("config.toml");

    if !path.exists() {
        return Ok(UserDefaults::default());
    }

    let contents = fs::read_to_string(&path)?;
    let defaults: UserDefaults = toml::from_str(&contents)?;
    Ok(defaults)
}

/// Find the default external template folder.
///
/// Installed distributions should put `templates/` beside the executable.
/// During development, Cargo puts the executable under `target/`, so the
/// current directory's `templates/` folder is used as a convenient fallback.
fn default_template_folder() -> PathBuf {
    if let Ok(executable_path) = env::current_exe() {
        if let Some(executable_folder) = executable_path.parent() {
            let nearby_templates = executable_folder.join("templates");
            if nearby_templates.is_dir() {
                return nearby_templates;
            }
        }
    }

    PathBuf::from("templates")
}

/// Read command-line options, ask for any missing answers, and return the settings.
///
/// The `Result` return type allows input errors and user cancellation to stop generation.
pub fn parse_args() -> Result<PluginConfig, Box<dyn Error>> {
    let defaults = load_user_defaults()?;

    // `env::args()` includes the program name as its first item.
    // `skip(1)` ignores that item and leaves only what the user typed.
    let mut args = env::args().skip(1);

    // `None` means the user has not supplied that value yet.
    let mut name = None;
    let mut description = None;
    let mut cli_origin = None;
    let mut plugin_type = None;
    // Outer None means unanswered; Some(None) means explicitly no version.
    let mut min_studip_version: Option<Option<String>> = None;
    let mut max_studip_version: Option<Option<String>> = None;
    let mut with_page = None;
    let mut with_migration = None;
    let mut is_autoloader = None;
    let mut is_bindtextdomain = None;

    // CLI values override config-file defaults.
    let mut cli_output = None;

    // Find the templates beside the executable, or use ./templates in development.
    let mut template_folder = default_template_folder();

    // Unless the flag is present, actually create the files.
    let mut dry_run = false;

    // Read options one at a time. The `match` below decides what each option means.
    while let Some(arg) = args.next() {
        match arg.as_str() {
            // `new` is an optional command name; it does not need a stored value.
            "new" => {}

            // These options take a value immediately after the option itself.
            "--name" | "-n" => name = args.next(),
            "--description" | "-d" => description = args.next(),
            "--origin" => cli_origin = args.next(),
            "--type" => {
                let type_name = args.next().ok_or("--type requires system or standard")?;
                plugin_type = Some(
                    PluginType::from_name(&type_name).ok_or("--type must be system or standard")?,
                );
            }
            "--min-version" => {
                let version = args.next().ok_or("--min-version requires a version")?;
                min_studip_version = Some(Some(version));
            }
            "--no-min-version" => min_studip_version = Some(None),
            "--max-version" => {
                let version = args.next().ok_or("--max-version requires a version")?;
                max_studip_version = Some(Some(version));
            }
            "--no-max-version" => max_studip_version = Some(None),

            // `Some(true)` and `Some(false)` record an explicit yes/no choice.
            "--page" => with_page = Some(true),
            "--no-page" => with_page = Some(false),
            "--migration" => with_migration = Some(true),
            "--no-migration" => with_migration = Some(false),
            "--autoloader" => is_autoloader = Some(true),
            "--no-autoloader" => is_autoloader = Some(false),
            "--bindtextdomain" => is_bindtextdomain = Some(true),
            "--no-bindtextdomain" => is_bindtextdomain = Some(false),

            // `ok_or` turns a missing next argument into a readable error.
            // `?` returns that error immediately from this function.
            "--output" | "-o" => {
                let folder = args.next().ok_or("--output requires a directory")?;
                cli_output = Some(PathBuf::from(folder));
            }

            // This option lets the user keep templates somewhere other than the default folder.
            "--template-dir" => {
                let folder = args.next().ok_or("--template-dir requires a directory")?;
                template_folder = PathBuf::from(folder);
            }

            // This flag changes the behavior from writing files to previewing only.
            "--dry-run" => dry_run = true,

            // Print help and exit without starting the wizard.
            "--help" | "-h" => {
                println!(
                    "Usage: plugin_generator new 
                    [--name NAME] 
                    [--description TEXT] 
                    [--origin ORIGIN] 
                    [--type system|standard] 
                    [--min-version VERSION|--no-min-version] 
                    [--max-version VERSION|--no-max-version] 
                    [--page|--no-page] 
                    [--migration|--no-migration] 
                    [--autoloader|--no-autoloader] 
                    [--bindtextdomain|--no-bindtextdomain]
                    [--output DIR] 
                    [--template-dir DIR] 
                    [--dry-run]"
                );
                std::process::exit(0);
            }

            // Any other word beginning with `-` looks like an unknown option.
            value if value.starts_with('-') => {
                return Err(format!("Unknown option: {value}").into());
            }

            // A bare word is treated as the plugin name, e.g. `new MyPlugin`.
            value => {
                // `replace` returns the previous value. If one existed, the
                // name was supplied twice, so report that as an error.
                if name.replace(value.to_owned()).is_some() {
                    return Err("Plugin name was provided more than once".into());
                }
            }
        }
    }

    // Priority: CLI value, config file, then built-in default.
    let output = cli_output
        .or(defaults.output)
        .ok_or("Output directory is missing: set `output` in config.toml or pass --output")?;
    let origin_default = defaults.origin;

    // Remember whether any answer is missing. The wizard asks for missing values
    // and later shows a final confirmation only when interactive input was needed.
    let interactive = name.is_none()
        || description.is_none()
        || cli_origin.is_none()
        || plugin_type.is_none()
        || min_studip_version.is_none()
        || max_studip_version.is_none()
        || with_page.is_none()
        || with_migration.is_none()
        || is_bindtextdomain.is_none()
        || is_autoloader.is_none();

    // `match` uses the command-line value when present, otherwise it opens a prompt.
    // `Text` is the text-entry widget provided by the `inquire` crate.
    let name = match name {
        Some(value) => value,
        None => Text::new("Plugin name (PHP class name):")
            .with_help_message("Use ASCII letters, digits and _, starting with a letter or _")
            .prompt()?,
    };

    // Reject invalid PHP class names before using the name in file paths or PHP code.
    if !PluginConfig::is_valid_php_identifier(&name) {
        return Err(format!("'{name}' is not a valid PHP class name (use ASCII letters, digits and _, starting with a letter or _)").into());
    }

    // Ask for the description only if it was not passed with --description.
    let description = match description {
        Some(value) => value,
        None => Text::new("Short description:")
            .with_default("A new Stud.IP plugin")
            .prompt()?,
    };

    // An empty answer means the user accepted the default description.
    let description = if description.is_empty() {
        "A new Stud.IP plugin".to_owned()
    } else {
        description
    };

    // A configured origin is shown as the prompt suggestion; an explicit CLI
    // value takes precedence over both the config and the built-in default.
    let origin = match cli_origin {
        Some(value) => value,
        None => {
            let origin_default = origin_default
                .ok_or("Origin is missing: set `origin` in config.toml or pass --origin")?;
            Text::new("Origin:")
                .with_default(&origin_default)
                .prompt()?
        }
    };

    // Ask which Stud.IP interface the main class should implement.
    let plugin_type = match plugin_type {
        Some(value) => value,
        None => {
            let selected_type = Select::new("Plugin type:", vec!["SystemPlugin", "StandardPlugin"])
                .with_help_message("Choose the Stud.IP plugin interface for the main class")
                .prompt()?;

            // Convert the selected label into the enum used by the rest of the program.
            PluginType::from_name(selected_type).ok_or("Unknown plugin type selected")?
        }
    };

    // The minimum and maximum version questions are independent.
    let min_studip_version = match min_studip_version {
        Some(cli_value) => cli_value,
        None => match defaults.min_version {
            Some(value) => Some(value),
            None => ask_for_version("Set a minimum Stud.IP version?", "Minimum Stud.IP version:")?,
        },
    };
    let max_studip_version = match max_studip_version {
        Some(cli_value) => cli_value,
        None => match defaults.max_version {
            Some(value) => Some(value),
            None => ask_for_version("Set a maximum Stud.IP version?", "Maximum Stud.IP version:")?,
        },
    };

    // Should add an StudipAutoloader to the generated plugin class.
    let is_autoloader = match is_autoloader {
        Some(value) => value,
        None => ask_yes_no("Add StudipAutoloader to the plugin class?")?, // None => Confirm::new("Add StudipAutoloader to the plugin class?")
                                                                          //     .with_default(false)
                                                                          //     .prompt()?,
    };

    // Should add an bindtextdomain to the generated plugin class.
    let is_bindtextdomain = match is_bindtextdomain {
        Some(value) => value,
        None => ask_yes_no("Add bindtextdomain to the plugin class?")?, // .with_default(false)
                                                                        // .prompt()?,
    };

    // If either component choice is missing, show one checklist for both options.
    let selected_components = if with_page.is_none() || with_migration.is_none() {
        MultiSelect::new(
            "Select components to include:",
            vec![
                "Page (controller + index view)",
                "Initial database migration",
            ],
        )
        .with_help_message("Use Space to toggle, Enter to continue")
        .prompt()?
    } else {
        Vec::new()
    };

    // `contains` checks whether the user selected a particular checkbox.
    let with_page = match with_page {
        Some(value) => value,
        None => selected_components.contains(&"Page (controller + index view)"),
    };
    let with_migration = match with_migration {
        Some(value) => value,
        None => selected_components.contains(&"Initial database migration"),
    };

    // Only ask for confirmation in the wizard; fully supplied CLI arguments need no prompt.
    if interactive && !ask_yes_no("Generate this plugin?")?
    // .with_default(true)
    // .prompt()?
    {
        return Err("Generation cancelled".into());
    }

    // Put all collected answers into one value and return it to `main`.
    Ok(PluginConfig {
        name,
        description,
        origin,
        min_studip_version,
        max_studip_version,
        plugin_type,
        with_page,
        with_migration,
        is_autoloader,
        is_bindtextdomain,
        output,
        template_folder,
        dry_run,
    })
}

/// Ask whether to include a version, and collect its value when the answer is yes.
fn ask_for_version(question: &str, version_prompt: &str) -> Result<Option<String>, Box<dyn Error>> {
    let include_version = Confirm::new(question).with_default(false).prompt()?;

    if !include_version {
        return Ok(None);
    }

    // Require a value so that an enabled version field is never blank.
    loop {
        let version = Text::new(version_prompt).prompt()?;
        if !version.trim().is_empty() {
            return Ok(Some(version));
        }

        println!("Version cannot be empty.");
    }
}

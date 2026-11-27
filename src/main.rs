// `mod` tells Rust to compile the named module. By default, each one lives
// in a file with the same name under `src/`.
mod cli;
mod config;
mod file_generators;
mod generator;
mod templates;

/// This is the program's starting point.
///
/// `Result` lets `main` return either success (`Ok`) or an error (`Err`).
/// `?` passes an error back to the operating system so Rust can print it.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read settings from command-line options or ask the user questions.
    let config = cli::parse_args()?;

    // Use those settings to prepare and write the new plugin files.
    generator::write_plugin(&config)
}

mod catalog;
mod config;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use config::Config;

#[derive(Parser)]
#[command(version, about = "Find FiveM blips and export map resources")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Find sprites by name or numeric ID")]
    Search { query: String },
    #[command(about = "Validate a TOML blip config")]
    Check { config: PathBuf },
    #[command(about = "Export a FiveM resource from a TOML blip config")]
    Export {
        config: PathBuf,
        #[arg(
            short,
            long,
            default_value = ".",
            help = "Existing parent directory for the resource"
        )]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<()> {
    match command {
        Command::Search { query } => {
            let query = catalog::normalize(&query);
            anyhow::ensure!(!query.is_empty(), "enter a sprite name or ID");
            let id = query.parse::<u16>().ok();
            let mut found = false;
            for (sprite_id, name) in catalog::sprites() {
                if id == Some(sprite_id) || (id.is_none() && name.contains(&query)) {
                    println!("{sprite_id}\t{name}");
                    found = true;
                }
            }
            anyhow::ensure!(found, "no sprites match {query:?}");
        }
        Command::Check { config } => {
            let config = Config::read(&config)?;
            config.render_client()?;
            println!("{}: {} valid blip(s)", config.resource, config.blips.len());
        }
        Command::Export { config, out } => {
            let config = Config::read(&config)?;
            let client = config.render_client()?;
            let path = out.join(&config.resource);
            export(&path, &client)?;
            println!(
                "Exported {} blip(s) to {}",
                config.blips.len(),
                path.display()
            );
            println!("ensure {}", config.resource);
        }
    }
    Ok(())
}

fn export(path: &Path, client: &str) -> Result<()> {
    fs::create_dir(path).with_context(|| format!("could not create {}", path.display()))?;
    let files = [
        ("client.lua", client),
        ("fxmanifest.lua", include_str!("fxmanifest.lua")),
    ];
    for (index, (name, contents)) in files.iter().enumerate() {
        let file = path.join(name);
        if let Err(error) = fs::write(&file, contents) {
            for (name, _) in &files[..=index] {
                let _ = fs::remove_file(path.join(name));
            }
            let _ = fs::remove_dir(path);
            return Err(error).with_context(|| format!("could not write {}", file.display()));
        }
    }
    Ok(())
}

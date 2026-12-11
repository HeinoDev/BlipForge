use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

use blipforge::{Config, catalog};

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
            anyhow::ensure!(!query.trim().is_empty(), "enter a sprite name or ID");
            let mut found = false;
            for sprite in catalog::search(&query) {
                println!("{}\t{}", sprite.id, sprite.name);
                found = true;
            }
            anyhow::ensure!(found, "no sprites match {:?}", catalog::normalize(&query));
        }
        Command::Check { config } => {
            let config = Config::read(&config)?;
            config.render_client()?;
            println!("{}: {} valid blip(s)", config.resource, config.blips.len());
        }
        Command::Export { config, out } => {
            let config = Config::read(&config)?;
            let path = config.export(&out)?;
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

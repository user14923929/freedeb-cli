mod api;
mod backend;
mod cli;
mod registry;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();
    let install_backend = backend::apt::AptBackend::new();
    let mut reg = registry::Registry::load()?;

    match cli.command {
        Commands::Install { name } => cli::commands::install(&name, &install_backend, &mut reg)?,
        Commands::Remove { name, purge } => {
            cli::commands::remove(&name, purge, &install_backend, &mut reg)?
        }
        Commands::Update => cli::commands::update()?,
        Commands::Upgrade { name } => {
            cli::commands::upgrade(name.as_deref(), &install_backend, &mut reg)?
        }
        Commands::List => cli::commands::list(&reg),
    }

    Ok(())
}
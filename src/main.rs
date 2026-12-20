mod cli;

use anyhow::Result;
use clap::Parser;

use cli::Cli;

fn main() -> Result<()> {
    let cli = Cli::parse();
    run(cli)
}

/// Dispatch the parsed command. Every subcommand is a stub for now.
fn run(cli: Cli) -> Result<()> {
    eprintln!("`{}` is not implemented yet", cli.command.name());
    Ok(())
}

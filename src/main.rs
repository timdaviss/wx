use anyhow::Result;
use clap::Parser;

use wx::cli::{Cli, Command};
use wx::client::LiveHttpClient;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = LiveHttpClient;

    match &cli.command {
        Command::Now(args) => wx::commands::now::run(&client, args),
        Command::Forecast(args) => wx::commands::forecast::run(&client, args),
        Command::History(args) => wx::commands::history::run(&client, args),
        Command::Air(args) => wx::commands::air::run(&client, args),
        Command::Marine(args) => wx::commands::marine::run(&client, args),
    }
}

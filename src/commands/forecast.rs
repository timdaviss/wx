use anyhow::{bail, Result};

use crate::cli::ForecastArgs;
use crate::client::HttpClient;

/// Run the `wx forecast` command.
///
/// Not yet implemented. This is a placeholder for agents to build out.
/// See `now.rs` for the pattern to follow.
pub fn run(_client: &dyn HttpClient, _args: &ForecastArgs) -> Result<()> {
    bail!("The forecast command is not yet implemented. Want to build it?")
}

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "wx", version, about = "A friendly weather CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Get current weather conditions
    Now(NowArgs),

    /// Get a multi-day forecast (not yet implemented)
    Forecast(ForecastArgs),
}

#[derive(Parser, Debug)]
pub struct NowArgs {
    /// Location name (city, address, etc.)
    pub location: String,

    /// Output format
    #[arg(long, default_value = "text")]
    pub format: OutputFormat,

    /// Unit system for temperatures and wind speed
    #[arg(long, default_value = "metric")]
    pub units: Units,
}

#[derive(Parser, Debug)]
pub struct ForecastArgs {
    /// Location name
    pub location: String,

    /// Number of days to forecast
    #[arg(long, default_value = "3")]
    pub days: u8,

    /// Output format
    #[arg(long, default_value = "text")]
    pub format: OutputFormat,

    /// Unit system for temperatures and wind speed
    #[arg(long, default_value = "metric")]
    pub units: Units,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    /// Comma-separated values, one row per result
    Csv,
    /// Aligned columnar table
    Table,
}

/// Unit system to use for temperature, wind speed, and precipitation.
#[derive(Debug, Clone, ValueEnum, PartialEq)]
pub enum Units {
    /// SI/metric units: °C, km/h, mm (default)
    Metric,
    /// Imperial units: °F, mp/h, inch
    Imperial,
}

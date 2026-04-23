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

    /// Get a multi-day forecast
    Forecast(ForecastArgs),

    /// Get historical weather for a date range
    History(HistoryArgs),

    /// Get current air quality (PM2.5, PM10, AQI)
    Air(AirArgs),

    /// Get hourly marine / wave conditions
    Marine(MarineArgs),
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

#[derive(Parser, Debug)]
pub struct AirArgs {
    /// Location name (city, address, etc.)
    pub location: String,

    /// Output format
    #[arg(long, default_value = "text")]
    pub format: OutputFormat,
}

#[derive(Parser, Debug)]
pub struct MarineArgs {
    /// Location name (city, coastal town, etc.)
    pub location: String,

    /// Output format
    #[arg(long, default_value = "text")]
    pub format: OutputFormat,

    /// Unit system for wave height (metric = m, imperial = ft)
    #[arg(long, default_value = "metric")]
    pub units: Units,
}

#[derive(Parser, Debug)]
pub struct HistoryArgs {
    /// Location name (city, address, etc.)
    pub location: String,

    /// Start date in YYYY-MM-DD format
    #[arg(long)]
    pub start: String,

    /// End date in YYYY-MM-DD format
    #[arg(long)]
    pub end: String,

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
    /// Imperial units: °F, mph, inch
    Imperial,
}

impl Units {
    /// Return the Open-Meteo query-string fragment for the chosen unit system.
    ///
    /// Returns an empty string for [`Units::Metric`] (the API default), or
    /// the full parameter string for [`Units::Imperial`].
    ///
    /// # Examples
    ///
    /// ```
    /// use wx::cli::Units;
    ///
    /// assert_eq!(Units::Metric.as_query_params(), "");
    /// assert!(Units::Imperial.as_query_params().contains("fahrenheit"));
    /// ```
    pub fn as_query_params(&self) -> &'static str {
        match self {
            Units::Metric => "",
            Units::Imperial => {
                "&temperature_unit=fahrenheit&wind_speed_unit=mph&precipitation_unit=inch"
            }
        }
    }

    /// Return the Open-Meteo marine query-string fragment for the chosen unit system.
    ///
    /// Returns an empty string for [`Units::Metric`] (the API default), or
    /// the `length_unit=imperial` parameter for [`Units::Imperial`] (wave
    /// heights in feet instead of metres).
    ///
    /// # Examples
    ///
    /// ```
    /// use wx::cli::Units;
    ///
    /// assert_eq!(Units::Metric.as_marine_query_params(), "");
    /// assert!(Units::Imperial.as_marine_query_params().contains("imperial"));
    /// ```
    pub fn as_marine_query_params(&self) -> &'static str {
        match self {
            Units::Metric => "",
            Units::Imperial => "&length_unit=imperial",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Units::as_query_params ─────────────────────────────────────────────

    #[test]
    fn test_metric_query_params_is_empty() {
        assert_eq!(Units::Metric.as_query_params(), "");
    }

    #[test]
    fn test_imperial_query_params_contains_fahrenheit() {
        assert!(
            Units::Imperial.as_query_params().contains("fahrenheit"),
            "imperial params should request fahrenheit temperatures"
        );
    }

    #[test]
    fn test_imperial_query_params_contains_mph() {
        assert!(
            Units::Imperial.as_query_params().contains("mph"),
            "imperial params should request mph wind speed"
        );
    }

    #[test]
    fn test_imperial_query_params_contains_inch() {
        assert!(
            Units::Imperial.as_query_params().contains("inch"),
            "imperial params should request inch precipitation"
        );
    }

    #[test]
    fn test_imperial_query_params_starts_with_ampersand() {
        // The fragment is appended directly after the last required param, so
        // it must begin with '&' to form a valid query string.
        assert!(
            Units::Imperial.as_query_params().starts_with('&'),
            "imperial query params fragment must start with '&'"
        );
    }

    // ── Units::as_marine_query_params ─────────────────────────────────────

    #[test]
    fn test_marine_metric_query_params_is_empty() {
        assert_eq!(Units::Metric.as_marine_query_params(), "");
    }

    #[test]
    fn test_marine_imperial_query_params_contains_imperial() {
        assert!(
            Units::Imperial.as_marine_query_params().contains("imperial"),
            "marine imperial params should request imperial length unit"
        );
    }

    #[test]
    fn test_marine_imperial_query_params_starts_with_ampersand() {
        assert!(
            Units::Imperial.as_marine_query_params().starts_with('&'),
            "marine imperial query params fragment must start with '&'"
        );
    }

    // ── metric and imperial are distinct ──────────────────────────────────

    #[test]
    fn test_metric_and_imperial_query_params_differ() {
        assert_ne!(
            Units::Metric.as_query_params(),
            Units::Imperial.as_query_params(),
            "metric and imperial params must differ"
        );
    }

    #[test]
    fn test_marine_metric_and_imperial_query_params_differ() {
        assert_ne!(
            Units::Metric.as_marine_query_params(),
            Units::Imperial.as_marine_query_params(),
            "metric and imperial marine params must differ"
        );
    }
}

use anyhow::{bail, Result};

use crate::cli::{ForecastArgs, OutputFormat};
use crate::client::HttpClient;
use crate::format;
use crate::types::{ForecastResponse, GeocodingResponse};

/// Resolve a location name to coordinates via Open-Meteo geocoding.
fn geocode(client: &dyn HttpClient, location: &str) -> Result<(String, f64, f64)> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        urlencoding(location)
    );
    let body = client.get(&url)?;
    let geo: GeocodingResponse = serde_json::from_str(&body)?;

    match geo.results.first() {
        Some(result) => Ok((result.display_name(), result.latitude, result.longitude)),
        None => bail!("Location not found: {location}"),
    }
}

/// Fetch daily forecast for the given coordinates.
///
/// Requests `days` days of data with temperature, weather code,
/// precipitation, and wind speed.
fn fetch_forecast(client: &dyn HttpClient, lat: f64, lon: f64, days: u8) -> Result<ForecastResponse> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast\
         ?latitude={lat}&longitude={lon}\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,wind_speed_10m_max\
         &forecast_days={days}"
    );
    let body = client.get(&url)?;
    let forecast: ForecastResponse = serde_json::from_str(&body)?;
    Ok(forecast)
}

/// Run the `wx forecast` command.
pub fn run(client: &dyn HttpClient, args: &ForecastArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let forecast = fetch_forecast(client, lat, lon, args.days)?;

    match args.format {
        OutputFormat::Text => {
            let output = format::text::format_forecast(&display_name, &forecast);
            print!("{output}");
        }
        OutputFormat::Json => {
            bail!("JSON output is not yet implemented for forecast");
        }
    }

    Ok(())
}

/// Minimal URL encoding for location names (shared with the `now` command).
fn urlencoding(s: &str) -> String {
    s.replace(' ', "%20")
        .replace('&', "%26")
        .replace('?', "%3F")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::MockHttpClient;

    fn mock_with_london() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let forecast_response = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        mock.on_url_containing("api.open-meteo.com/v1/forecast", &forecast_response);

        mock
    }

    #[test]
    fn test_forecast_london_text() {
        let mock = mock_with_london();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "forecast command failed: {result:?}");
    }

    #[test]
    fn test_forecast_london_output_contains_location() {
        // Capture via format directly to inspect output.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body = std::fs::read_to_string("tests/fixtures/forecast_london.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::text::format_forecast(&display_name, &forecast);
        assert!(output.contains("London"), "output should contain London");
        assert!(output.contains("2026-04-18"), "output should contain first date");
        assert!(output.contains("17.4"), "output should contain max temperature");
        assert!(output.contains("\u{b0}C"), "output should contain temperature unit");
    }

    #[test]
    fn test_forecast_location_not_found() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = ForecastArgs {
            location: "atlantis".to_string(),
            days: 3,
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_err(), "expected error for unknown location");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Location not found"),
            "error should mention 'Location not found', got: {msg}"
        );
    }

    #[test]
    fn test_forecast_json_not_implemented() {
        let mock = mock_with_london();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Json,
        };
        let result = run(&mock, &args);
        assert!(result.is_err(), "JSON format should return an error");
    }

    #[test]
    fn test_geocode_london() {
        let mock = mock_with_london();
        let (name, lat, lon) = geocode(&mock, "london").unwrap();
        assert!(name.contains("London"));
        assert!((lat - 51.5085).abs() < 0.01);
        assert!((lon - (-0.1257)).abs() < 0.01);
    }

    #[test]
    fn test_urlencoding_space() {
        assert_eq!(urlencoding("new york"), "new%20york");
    }

    #[test]
    fn test_urlencoding_plain() {
        assert_eq!(urlencoding("london"), "london");
    }

    #[test]
    fn test_urlencoding_multiple_spaces() {
        assert_eq!(urlencoding("los angeles ca"), "los%20angeles%20ca");
    }

    #[test]
    fn test_urlencoding_ampersand() {
        assert_eq!(urlencoding("fish&chips"), "fish%26chips");
    }

    #[test]
    fn test_urlencoding_question_mark() {
        assert_eq!(urlencoding("what?town"), "what%3Ftown");
    }

    #[test]
    fn test_urlencoding_all_special_chars() {
        assert_eq!(urlencoding("a b&c?d"), "a%20b%26c%3Fd");
    }

    #[test]
    fn test_fetch_forecast_london() {
        let mock = mock_with_london();
        let result = fetch_forecast(&mock, 51.5085, -0.1257, 3);
        assert!(result.is_ok(), "fetch_forecast failed: {result:?}");
        let forecast = result.unwrap();
        assert_eq!(forecast.daily.time.len(), 3, "expected 3 forecast days");
        assert_eq!(forecast.daily.time[0], "2026-04-18");
        assert!(
            (forecast.daily.temperature_2m_max[0] - 17.4).abs() < 0.01,
            "unexpected max temperature"
        );
    }
}

use anyhow::{bail, Result};

use crate::cli::{NowArgs, OutputFormat};
use crate::client::HttpClient;
use crate::format;
use crate::types::{CurrentWeatherResponse, GeocodingResponse};

/// Resolve a location name to coordinates via Open-Meteo geocoding.
fn geocode(client: &dyn HttpClient, location: &str) -> Result<(String, f64, f64)> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        urlencoding(location)
    );
    let body = client.get(&url)?;
    let geo: GeocodingResponse = serde_json::from_str(&body)?;

    match geo.results.first() {
        Some(result) => Ok((
            result.display_name(),
            result.latitude,
            result.longitude,
        )),
        None => bail!("Location not found: {location}"),
    }
}

/// Fetch current weather for the given coordinates.
fn fetch_current(client: &dyn HttpClient, lat: f64, lon: f64) -> Result<CurrentWeatherResponse> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,weather_code,wind_speed_10m,relative_humidity_2m"
    );
    let body = client.get(&url)?;
    let weather: CurrentWeatherResponse = serde_json::from_str(&body)?;
    Ok(weather)
}

/// Run the `wx now` command.
pub fn run(client: &dyn HttpClient, args: &NowArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let weather = fetch_current(client, lat, lon)?;

    match args.format {
        OutputFormat::Text => {
            let output = format::text::format_current(&display_name, &weather);
            print!("{output}");
        }
        OutputFormat::Json => {
            bail!("JSON output is not yet implemented");
        }
    }

    Ok(())
}

/// Minimal URL encoding for location names.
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

        let weather_response = std::fs::read_to_string("tests/fixtures/now_london.json")
            .expect("fixture now_london.json");
        mock.on_url_containing("api.open-meteo.com/v1/forecast", &weather_response);

        mock
    }

    fn mock_with_tokyo() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_tokyo.json")
            .expect("fixture geocode_tokyo.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let weather_response = std::fs::read_to_string("tests/fixtures/now_tokyo.json")
            .expect("fixture now_tokyo.json");
        mock.on_url_containing("api.open-meteo.com/v1/forecast", &weather_response);

        mock
    }

    #[test]
    fn test_now_london_text() {
        let mock = mock_with_london();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "now command failed: {result:?}");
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
    fn test_json_format_not_yet_implemented() {
        let mock = mock_with_london();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Json,
        };
        let result = run(&mock, &args);
        assert!(result.is_err());
    }

    #[test]
    fn test_now_tokyo_succeeds() {
        let mock = mock_with_tokyo();
        let args = NowArgs {
            location: "tokyo".to_string(),
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "now command failed for tokyo: {result:?}");
    }

    #[test]
    fn test_now_tokyo_output_contains_expected_fields() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_tokyo.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body = std::fs::read_to_string("tests/fixtures/now_tokyo.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::text::format_current(&display_name, &weather);
        assert!(output.contains("Tokyo"), "output should contain Tokyo");
        assert!(output.contains("11"), "output should contain temperature 11");
        assert!(output.contains("\u{b0}C"), "output should contain unit \u{b0}C");
        assert!(output.contains("Overcast"), "output should contain weather description");
        assert!(output.contains("99"), "output should contain humidity 99");
    }

    #[test]
    fn test_urlencoding_plain_text() {
        assert_eq!(urlencoding("london"), "london");
    }

    #[test]
    fn test_urlencoding_space() {
        assert_eq!(urlencoding("new york"), "new%20york");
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
    fn test_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        // Return an empty results array to simulate a location that isn't found.
        mock.on_url_containing(
            "geocoding-api.open-meteo.com",
            r#"{"results":[]}"#,
        );
        let args = NowArgs {
            location: "atlantis".to_string(),
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_err(), "expected error for unknown location");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Location not found"),
            "error message should mention 'Location not found', got: {msg}"
        );
    }
}

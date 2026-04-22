use anyhow::Result;

use crate::cli::MarineArgs;
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::MarineResponse;

/// Fetch hourly marine / wave conditions for the given coordinates.
fn fetch_marine(client: &dyn HttpClient, lat: f64, lon: f64) -> Result<MarineResponse> {
    let url = format!(
        "https://marine-api.open-meteo.com/v1/marine\
         ?latitude={lat}&longitude={lon}\
         &hourly=wave_height,wave_period,wave_direction&forecast_days=1"
    );
    let body = client.get(&url)?;
    let marine: MarineResponse = serde_json::from_str(&body)?;
    Ok(marine)
}

/// Run the `wx marine` command.
pub fn run(client: &dyn HttpClient, args: &MarineArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let marine = fetch_marine(client, lat, lon)?;
    format::render_marine(&display_name, &marine, &args.format);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::OutputFormat;
    use crate::client::MockHttpClient;

    fn mock_with_london() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let marine_response = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        mock.on_url_containing("marine-api.open-meteo.com", &marine_response);

        mock
    }

    // ── run() smoke tests ─────────────────────────────────────────────────────

    #[test]
    fn test_marine_london_text_succeeds() {
        let mock = mock_with_london();
        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "marine text format failed: {result:?}");
    }

    #[test]
    fn test_marine_london_json_succeeds() {
        let mock = mock_with_london();
        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Json,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "marine JSON format should succeed: {result:?}");
    }

    #[test]
    fn test_marine_london_csv_succeeds() {
        let mock = mock_with_london();
        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Csv,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "marine CSV format should succeed: {result:?}");
    }

    #[test]
    fn test_marine_london_table_succeeds() {
        let mock = mock_with_london();
        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Table,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "marine Table format should succeed: {result:?}");
    }

    #[test]
    fn test_marine_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = MarineArgs {
            location: "atlantis".to_string(),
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

    // ── fetch_marine unit tests ───────────────────────────────────────────────

    #[test]
    fn test_fetch_marine_london() {
        let mock = mock_with_london();
        let result = fetch_marine(&mock, 51.5085, -0.1257);
        assert!(result.is_ok(), "fetch_marine failed: {result:?}");
        let marine = result.unwrap();
        assert_eq!(marine.hourly.time.len(), 3);
        assert!(
            (marine.hourly.wave_height[0] - 1.2).abs() < 0.01,
            "unexpected wave height: {}",
            marine.hourly.wave_height[0]
        );
        assert!(
            (marine.hourly.wave_period[0] - 6.5).abs() < 0.01,
            "unexpected wave period: {}",
            marine.hourly.wave_period[0]
        );
        assert!(
            (marine.hourly.wave_direction[0] - 240.0).abs() < 0.01,
            "unexpected wave direction: {}",
            marine.hourly.wave_direction[0]
        );
    }

    #[test]
    fn test_fetch_marine_url_uses_marine_api() {
        // The mock only responds to marine-api.open-meteo.com, so if the wrong
        // URL is built the call fails — proving the right endpoint is used.
        let mock = mock_with_london();
        let result = fetch_marine(&mock, 51.5085, -0.1257);
        assert!(
            result.is_ok(),
            "marine command must use marine-api.open-meteo.com: {result:?}"
        );
    }

    #[test]
    fn test_fetch_marine_units() {
        let mock = mock_with_london();
        let marine = fetch_marine(&mock, 51.5085, -0.1257).unwrap();
        assert_eq!(marine.hourly_units.wave_height, "m");
        assert_eq!(marine.hourly_units.wave_period, "s");
        assert_eq!(marine.hourly_units.wave_direction, "°");
    }

    // ── format output tests ───────────────────────────────────────────────────

    #[test]
    fn test_marine_text_contains_location() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London, England, United Kingdom", &marine);
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_marine_text_contains_wave_height() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London", &marine);
        assert!(output.contains("1.2"), "output should contain wave height 1.2");
    }

    #[test]
    fn test_marine_text_contains_wave_period() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London", &marine);
        assert!(output.contains("6.5"), "output should contain wave period 6.5");
    }

    #[test]
    fn test_marine_text_contains_timestamp() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London", &marine);
        assert!(
            output.contains("2026-04-18T00:00"),
            "output should contain first timestamp"
        );
    }

    #[test]
    fn test_marine_text_contains_units_header() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London", &marine);
        assert!(output.contains('m'), "output should include wave height unit m");
        assert!(output.contains('s'), "output should include wave period unit s");
    }

    #[test]
    fn test_marine_text_row_count() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = crate::format::text::format_marine("London", &marine);
        let lines: Vec<&str> = output.lines().collect();
        // 1 title + 1 column header + 1 units row + 3 data rows = 6
        assert_eq!(lines.len(), 6, "expected 6 lines, got:\n{output}");
    }

    #[test]
    fn test_marine_json_output_is_valid_json() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::json::format_marine_json(&display_name, &marine);
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_marine_csv_output_has_header() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::csv::format_marine_csv("London", &marine);
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "CSV header should contain 'location'");
        assert!(first_line.contains("wave_height"), "CSV header should contain 'wave_height'");
    }

    #[test]
    fn test_marine_table_output_has_separator() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::table::format_marine_table("London", &marine);
        assert!(output.contains('─'), "table output should have a separator line");
        assert!(output.contains("1.2"), "table output should contain wave height from fixture");
    }
}

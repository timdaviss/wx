use anyhow::Result;

use crate::cli::AirArgs;
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::AirQualityResponse;

/// Fetch current air quality for the given coordinates.
fn fetch_air_quality(
    client: &dyn HttpClient,
    lat: f64,
    lon: f64,
) -> Result<AirQualityResponse> {
    let url = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality\
         ?latitude={lat}&longitude={lon}\
         &current=pm2_5,pm10,us_aqi,european_aqi"
    );
    let body = client.get(&url)?;
    let air: AirQualityResponse = serde_json::from_str(&body)?;
    Ok(air)
}

/// Run the `wx air` command.
pub fn run(client: &dyn HttpClient, args: &AirArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let air = fetch_air_quality(client, lat, lon)?;
    format::render_air(&display_name, &air, &args.format)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::OutputFormat;
    use crate::client::MockHttpClient;
    use crate::types::us_aqi_category;

    fn mock_with_london() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let air_response = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        mock.on_url_containing("air-quality-api.open-meteo.com", &air_response);

        mock
    }

    // ── run() smoke tests ─────────────────────────────────────────────────────

    #[test]
    fn test_air_london_succeeds() {
        let mock = mock_with_london();
        let args = AirArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "air command failed: {result:?}");
    }

    #[test]
    fn test_air_london_json_succeeds() {
        let mock = mock_with_london();
        let args = AirArgs {
            location: "london".to_string(),
            format: OutputFormat::Json,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "air JSON format should succeed: {result:?}");
    }

    #[test]
    fn test_air_london_csv_succeeds() {
        let mock = mock_with_london();
        let args = AirArgs {
            location: "london".to_string(),
            format: OutputFormat::Csv,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "air CSV format should succeed: {result:?}");
    }

    #[test]
    fn test_air_london_table_succeeds() {
        let mock = mock_with_london();
        let args = AirArgs {
            location: "london".to_string(),
            format: OutputFormat::Table,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "air Table format should succeed: {result:?}");
    }

    #[test]
    fn test_air_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = AirArgs {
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

    // ── fetch_air_quality unit tests ──────────────────────────────────────────

    #[test]
    fn test_fetch_air_quality_london() {
        let mock = mock_with_london();
        let result = fetch_air_quality(&mock, 51.5085, -0.1257);
        assert!(result.is_ok(), "fetch_air_quality failed: {result:?}");
        let air = result.unwrap();
        assert_eq!(air.current.time, "2026-04-18T18:00");
        assert!(
            (air.current.pm2_5 - 8.2).abs() < 0.01,
            "unexpected PM2.5: {}",
            air.current.pm2_5
        );
        assert!(
            (air.current.pm10 - 14.7).abs() < 0.01,
            "unexpected PM10: {}",
            air.current.pm10
        );
        assert_eq!(air.current.us_aqi, 35);
        assert_eq!(air.current.european_aqi, 22);
        assert_eq!(air.current_units.pm2_5, "μg/m³");
        assert_eq!(air.current_units.us_aqi, "USAQI");
    }

    #[test]
    fn test_fetch_air_quality_url_uses_air_quality_api() {
        // The mock only responds to air-quality-api.open-meteo.com, so if the
        // wrong URL is built the call fails — proving the right endpoint is used.
        let mock = mock_with_london();
        let result = fetch_air_quality(&mock, 51.5085, -0.1257);
        assert!(
            result.is_ok(),
            "air command must use air-quality-api.open-meteo.com: {result:?}"
        );
    }

    // ── format output tests ───────────────────────────────────────────────────

    #[test]
    fn test_air_text_contains_location() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = crate::format::text::format_air("London, England, United Kingdom", &air);
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_air_text_contains_pm_values() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = crate::format::text::format_air("London", &air);
        assert!(output.contains("8.2"), "output should contain PM2.5 value");
        assert!(output.contains("14.7"), "output should contain PM10 value");
        assert!(output.contains("μg/m³"), "output should contain concentration unit");
    }

    #[test]
    fn test_air_text_contains_aqi_and_category() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = crate::format::text::format_air("London", &air);
        assert!(output.contains("35"), "output should contain US AQI value");
        assert!(output.contains("Good"), "output should contain AQI category 'Good'");
        assert!(output.contains("22"), "output should contain European AQI value");
    }

    #[test]
    fn test_air_text_contains_timestamp() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = crate::format::text::format_air("London", &air);
        assert!(output.contains("2026-04-18T18:00"), "output should contain measurement time");
    }

    #[test]
    fn test_air_json_output_is_valid_json() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = crate::format::json::format_air_json(&display_name, &air).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert!((parsed["pm2_5"].as_f64().unwrap() - 8.2).abs() < 0.001);
        assert_eq!(parsed["us_aqi_category"].as_str().unwrap(), "Good");
    }

    #[test]
    fn test_air_csv_output_has_header() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = crate::format::csv::format_air_csv("London", &air);
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "CSV header should contain 'location'");
        assert!(first_line.contains("pm2_5"), "CSV header should contain 'pm2_5'");
    }

    #[test]
    fn test_air_csv_output_has_content() {
        // Verify that format_air_csv emits correct PM2.5 (8.2), PM10 (14.7),
        // US AQI (35), AQI category ("Good"), and European AQI (22) values in
        // the data row when built from the air fixture — closing the gap where
        // the air CSV output path was only tested for header field names.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = crate::format::csv::format_air_csv(&display_name, &air);
        let lines: Vec<&str> = output.lines().collect();
        // header + 1 data row
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(lines[0].contains("location"), "header should contain 'location'");
        assert!(lines[0].contains("pm2_5"), "header should contain 'pm2_5'");
        assert!(lines[0].contains("us_aqi"), "header should contain 'us_aqi'");
        assert!(lines[0].contains("european_aqi"), "header should contain 'european_aqi'");
        assert!(
            lines[1].contains("8.2"),
            "data row should contain PM2.5 value 8.2"
        );
        assert!(
            lines[1].contains("14.7"),
            "data row should contain PM10 value 14.7"
        );
        assert!(
            lines[1].contains("35"),
            "data row should contain US AQI value 35"
        );
        assert!(
            lines[1].contains("Good"),
            "data row should contain AQI category 'Good'"
        );
        assert!(
            lines[1].contains("22"),
            "data row should contain European AQI value 22"
        );
        assert!(
            lines[1].contains("2026-04-18T18:00"),
            "data row should contain measurement timestamp"
        );
    }

    #[test]
    fn test_air_table_output_has_separator() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = crate::format::table::format_air_table("London", &air);
        assert!(output.contains('─'), "table output should have a separator line");
        assert!(output.contains("8.2"), "table output should contain PM2.5 from fixture");
    }

    #[test]
    fn test_air_table_output_has_content() {
        // Verify that format_air_table produces the expected location, all PM
        // values, AQI values, AQI category, and timestamp when built from the
        // air fixture — closing the gap where the air table output path had
        // only a smoke test.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = crate::format::table::format_air_table(&display_name, &air);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains('─'), "table output should contain separator");
        assert!(output.contains("8.2"), "table output should contain PM2.5 value 8.2");
        assert!(output.contains("14.7"), "table output should contain PM10 value 14.7");
        assert!(output.contains("\u{03bc}g/m\u{00b3}"), "table output should contain concentration unit");
        assert!(output.contains("35"), "table output should contain US AQI value 35");
        assert!(output.contains("Good"), "table output should contain AQI category 'Good'");
        assert!(output.contains("22"), "table output should contain European AQI value 22");
        assert!(output.contains("2026-04-18T18:00"), "table output should contain measurement timestamp");
    }

    // ── us_aqi_category tests ─────────────────────────────────────────────────

    #[test]
    fn test_us_aqi_category_good() {
        assert_eq!(us_aqi_category(0), "Good");
        assert_eq!(us_aqi_category(50), "Good");
    }

    #[test]
    fn test_us_aqi_category_moderate() {
        assert_eq!(us_aqi_category(51), "Moderate");
        assert_eq!(us_aqi_category(100), "Moderate");
    }

    #[test]
    fn test_us_aqi_category_unhealthy_sensitive() {
        assert_eq!(us_aqi_category(101), "Unhealthy for Sensitive Groups");
        assert_eq!(us_aqi_category(150), "Unhealthy for Sensitive Groups");
    }

    #[test]
    fn test_us_aqi_category_unhealthy() {
        assert_eq!(us_aqi_category(151), "Unhealthy");
        assert_eq!(us_aqi_category(200), "Unhealthy");
    }

    #[test]
    fn test_us_aqi_category_very_unhealthy() {
        assert_eq!(us_aqi_category(201), "Very Unhealthy");
        assert_eq!(us_aqi_category(300), "Very Unhealthy");
    }

    #[test]
    fn test_us_aqi_category_hazardous() {
        assert_eq!(us_aqi_category(301), "Hazardous");
        assert_eq!(us_aqi_category(500), "Hazardous");
    }
}

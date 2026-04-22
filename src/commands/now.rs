use anyhow::Result;

use crate::cli::{NowArgs, Units};
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::CurrentWeatherResponse;

/// Fetch current weather for the given coordinates.
fn fetch_current(
    client: &dyn HttpClient,
    lat: f64,
    lon: f64,
    units: &Units,
) -> Result<CurrentWeatherResponse> {
    let unit_params = units.as_query_params();
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,weather_code,wind_speed_10m,relative_humidity_2m{unit_params}"
    );
    let body = client.get(&url)?;
    let weather: CurrentWeatherResponse = serde_json::from_str(&body)?;
    Ok(weather)
}

/// Run the `wx now` command.
pub fn run(client: &dyn HttpClient, args: &NowArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let weather = fetch_current(client, lat, lon, &args.units)?;

    format::render_current(&display_name, &weather, &args.format)?;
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
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "now command failed: {result:?}");
    }

    #[test]
    fn test_now_london_json_succeeds() {
        let mock = mock_with_london();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Json,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "JSON format should succeed: {result:?}");
    }

    #[test]
    fn test_now_london_json_output_is_valid_json() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body = std::fs::read_to_string("tests/fixtures/now_london.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::json::format_current_json(&display_name, &weather).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert!(
            (parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001,
            "unexpected temperature in JSON output"
        );
    }

    #[test]
    fn test_now_tokyo_succeeds() {
        let mock = mock_with_tokyo();
        let args = NowArgs {
            location: "tokyo".to_string(),
            format: OutputFormat::Text,
            units: Units::Metric,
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
        assert!(output.contains("2026-04-18T18:00"), "output should contain observation time");
    }

    #[test]
    fn test_fetch_current_london() {
        let mock = mock_with_london();
        let result = fetch_current(&mock, 51.5085, -0.1257, &Units::Metric);
        assert!(result.is_ok(), "fetch_current failed: {result:?}");
        let weather = result.unwrap();
        assert!(
            (weather.current.temperature_2m - 15.8).abs() < 0.01,
            "unexpected temperature: {}",
            weather.current.temperature_2m
        );
        assert_eq!(weather.current.weather_code, 2);
        assert!(
            (weather.current.wind_speed_10m - 13.7).abs() < 0.01,
            "unexpected wind speed: {}",
            weather.current.wind_speed_10m
        );
        assert!(
            (weather.current.relative_humidity_2m - 38.0).abs() < 0.01,
            "unexpected humidity: {}",
            weather.current.relative_humidity_2m
        );
        assert_eq!(weather.current.time, "2026-04-18T18:00");
        assert_eq!(weather.current_units.temperature_2m, "\u{b0}C");
        assert_eq!(weather.current_units.wind_speed_10m, "km/h");
    }

    #[test]
    fn test_now_london_csv_succeeds() {
        let mock = mock_with_london();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Csv,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "CSV format should succeed: {result:?}");
    }

    #[test]
    fn test_now_london_csv_output_is_valid_csv() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body = std::fs::read_to_string("tests/fixtures/now_london.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::csv::format_current_csv(&display_name, &weather);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(lines[0].contains("location"), "header should contain 'location'");
        assert!(lines[1].contains("15.8"), "data row should contain temperature");
    }

    #[test]
    fn test_now_london_table_succeeds() {
        let mock = mock_with_london();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Table,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "Table format should succeed: {result:?}");
    }

    #[test]
    fn test_now_london_table_output_is_aligned() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body = std::fs::read_to_string("tests/fixtures/now_london.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::table::format_current_table(&display_name, &weather);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains("15.8"), "table output should contain temperature");
        assert!(output.contains("°C"), "table output should contain unit");
        assert!(output.contains('─'), "table output should contain separator");
    }

    fn mock_with_london_imperial() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let weather_response =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json")
                .expect("fixture now_london_imperial.json");
        mock.on_url_containing("api.open-meteo.com/v1/forecast", &weather_response);

        mock
    }

    #[test]
    fn test_now_london_imperial_succeeds() {
        let mock = mock_with_london_imperial();
        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "imperial units should succeed: {result:?}");
    }

    #[test]
    fn test_now_imperial_url_contains_unit_params() {
        // Verify that imperial units cause the correct query params to be appended.
        // We use a mock that only matches the imperial-specific param substring,
        // so the test fails if the URL is built without them.
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let weather_response =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json")
                .expect("fixture now_london_imperial.json");
        // Only match when the imperial parameters are present in the URL.
        mock.on_url_containing("temperature_unit=fahrenheit", &weather_response);

        let args = NowArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(
            result.is_ok(),
            "imperial URL params must be present in request: {result:?}"
        );
    }

    #[test]
    fn test_now_metric_url_omits_unit_params() {
        // Verify the Units helper returns the correct query-string fragments.
        assert_eq!(Units::Metric.as_query_params(), "");
        assert!(
            Units::Imperial.as_query_params().contains("fahrenheit"),
            "imperial params should mention fahrenheit"
        );
    }

    #[test]
    fn test_fetch_current_london_imperial() {
        let mock = mock_with_london_imperial();
        let result = fetch_current(&mock, 51.5085, -0.1257, &Units::Imperial);
        assert!(result.is_ok(), "fetch_current with imperial units failed: {result:?}");
        let weather = result.unwrap();
        assert!(
            (weather.current.temperature_2m - 60.4).abs() < 0.01,
            "unexpected °F temperature: {}",
            weather.current.temperature_2m
        );
        assert_eq!(weather.current_units.temperature_2m, "\u{b0}F");
        assert_eq!(weather.current_units.wind_speed_10m, "mp/h");
    }

    #[test]
    fn test_now_imperial_output_contains_imperial_units() {
        // Verify that text output produced from an imperial fixture contains
        // the expected imperial unit strings (°F, mp/h) and the correct temperature.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::text::format_current(&display_name, &weather);
        assert!(output.contains("London"), "output should contain location");
        assert!(output.contains("\u{b0}F"), "output should contain \u{b0}F temperature unit");
        assert!(output.contains("mp/h"), "output should contain mp/h wind unit");
        assert!(output.contains("60.4"), "output should contain temperature value 60.4 \u{b0}F");
        assert!(output.contains("8.5"), "output should contain wind speed 8.5 mp/h");
        assert!(output.contains("38"), "output should contain humidity 38%");
    }

    #[test]
    fn test_now_london_json_output_with_imperial_units() {
        // Verify that format_current_json produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::json::format_current_json(&display_name, &weather).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert!(
            (parsed["temperature"].as_f64().unwrap() - 60.4).abs() < 0.001,
            "unexpected temperature in imperial JSON output"
        );
        assert_eq!(
            parsed["temperature_unit"].as_str().unwrap(),
            "\u{b0}F",
            "temperature unit should be °F"
        );
        assert_eq!(
            parsed["wind_speed_unit"].as_str().unwrap(),
            "mp/h",
            "wind speed unit should be mp/h"
        );
        assert!(
            (parsed["wind_speed"].as_f64().unwrap() - 8.5).abs() < 0.001,
            "unexpected wind speed in imperial JSON output"
        );
        assert_eq!(
            parsed["humidity_unit"].as_str().unwrap(),
            "%",
            "humidity unit should be %"
        );
    }

    #[test]
    fn test_now_metric_json_output_contains_metric_units() {
        // Verify that format_current_json produces correct metric field values
        // and unit strings (°C, km/h, %) when the underlying data comes from
        // the metric fixture — the symmetric counterpart to
        // test_now_london_json_output_with_imperial_units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body = std::fs::read_to_string("tests/fixtures/now_london.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::json::format_current_json(&display_name, &weather).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert!(
            (parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001,
            "unexpected temperature in metric JSON output"
        );
        assert_eq!(
            parsed["temperature_unit"].as_str().unwrap(),
            "\u{b0}C",
            "temperature unit should be °C for metric"
        );
        assert_eq!(
            parsed["wind_speed_unit"].as_str().unwrap(),
            "km/h",
            "wind speed unit should be km/h for metric"
        );
        assert!(
            (parsed["wind_speed"].as_f64().unwrap() - 13.7).abs() < 0.001,
            "unexpected wind speed in metric JSON output"
        );
        assert_eq!(
            parsed["humidity_unit"].as_str().unwrap(),
            "%",
            "humidity unit should be % for metric"
        );
    }

    #[test]
    fn test_now_imperial_csv_output_contains_imperial_units() {
        // Verify that format_current_csv produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture —
        // closing the gap where now's CSV output path was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::csv::format_current_csv(&display_name, &weather);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(lines[0].contains("temperature_unit"), "header should contain 'temperature_unit'");
        assert!(lines[0].contains("wind_speed_unit"), "header should contain 'wind_speed_unit'");
        assert!(
            lines[1].contains("60.4"),
            "data row should contain imperial temperature 60.4 °F"
        );
        assert!(
            output.contains("\u{b0}F"),
            "CSV output should contain °F temperature unit"
        );
        assert!(
            output.contains("mp/h"),
            "CSV output should contain mp/h wind unit"
        );
        assert!(
            lines[1].contains("8.5"),
            "data row should contain wind speed 8.5 mp/h"
        );
        assert!(
            lines[1].contains("38"),
            "data row should contain humidity 38%"
        );
    }

    #[test]
    fn test_now_imperial_table_output_contains_imperial_units() {
        // Verify that format_current_table produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture —
        // closing the gap where the `now` table output path was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let weather_body =
            std::fs::read_to_string("tests/fixtures/now_london_imperial.json").unwrap();
        let weather: crate::types::CurrentWeatherResponse =
            serde_json::from_str(&weather_body).unwrap();

        let output = crate::format::table::format_current_table(&display_name, &weather);
        assert!(output.contains("London"), "table output should contain location");
        assert!(
            output.contains("\u{b0}F"),
            "table output should contain °F temperature unit"
        );
        assert!(
            output.contains("mp/h"),
            "table output should contain mp/h wind unit"
        );
        assert!(
            output.contains("60.4"),
            "table output should contain temperature value 60.4 °F"
        );
        assert!(
            output.contains("8.5"),
            "table output should contain wind speed 8.5 mp/h"
        );
        assert!(
            output.contains("38"),
            "table output should contain humidity 38%"
        );
        assert!(output.contains('─'), "table output should contain separator");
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
            units: Units::Metric,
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

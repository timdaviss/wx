use anyhow::Result;

use crate::cli::{MarineArgs, Units};
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::MarineResponse;

/// Fetch hourly marine / wave conditions for the given coordinates.
///
/// Pass `units = Units::Imperial` to receive wave heights in feet instead
/// of the default metres.
fn fetch_marine(client: &dyn HttpClient, lat: f64, lon: f64, units: &Units) -> Result<MarineResponse> {
    let unit_params = units.as_marine_query_params();
    let url = format!(
        "https://marine-api.open-meteo.com/v1/marine\
         ?latitude={lat}&longitude={lon}\
         &hourly=wave_height,wave_period,wave_direction&forecast_days=1{unit_params}"
    );
    let body = client.get(&url)?;
    let marine: MarineResponse = serde_json::from_str(&body)?;
    Ok(marine)
}

/// Run the `wx marine` command.
pub fn run(client: &dyn HttpClient, args: &MarineArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let marine = fetch_marine(client, lat, lon, &args.units)?;
    format::render_marine(&display_name, &marine, &args.format)?;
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

    fn mock_with_london_imperial() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let marine_response = std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
            .expect("fixture marine_london_imperial.json");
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
            units: Units::Metric,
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
            units: Units::Metric,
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
            units: Units::Metric,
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
            units: Units::Metric,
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
            units: Units::Metric,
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
        let result = fetch_marine(&mock, 51.5085, -0.1257, &Units::Metric);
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
        let result = fetch_marine(&mock, 51.5085, -0.1257, &Units::Metric);
        assert!(
            result.is_ok(),
            "marine command must use marine-api.open-meteo.com: {result:?}"
        );
    }

    #[test]
    fn test_fetch_marine_units() {
        let mock = mock_with_london();
        let marine = fetch_marine(&mock, 51.5085, -0.1257, &Units::Metric).unwrap();
        assert_eq!(marine.hourly_units.wave_height, "m");
        assert_eq!(marine.hourly_units.wave_period, "s");
        assert_eq!(marine.hourly_units.wave_direction, "°");
    }

    // ── imperial units tests ──────────────────────────────────────────────────

    #[test]
    fn test_marine_london_imperial_succeeds() {
        let mock = mock_with_london_imperial();
        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "imperial marine should succeed: {result:?}");
    }

    #[test]
    fn test_marine_london_imperial_run_succeeds() {
        // Verify that run() with Units::Imperial completes successfully for all
        // four output formats — closing the gap where the marine command's
        // run() was only smoke-tested with imperial units for the text format
        // and never exercised the full pipeline (geocode → fetch_marine with
        // imperial params → render) for json, csv, and table.
        for format in [
            OutputFormat::Text,
            OutputFormat::Json,
            OutputFormat::Csv,
            OutputFormat::Table,
        ] {
            let mock = mock_with_london_imperial();
            let args = MarineArgs {
                location: "london".to_string(),
                format,
                units: Units::Imperial,
            };
            let result = run(&mock, &args);
            assert!(
                result.is_ok(),
                "marine run() with imperial units failed: {result:?}"
            );
        }
    }

    #[test]
    fn test_fetch_marine_london_imperial() {
        let mock = mock_with_london_imperial();
        let result = fetch_marine(&mock, 51.5085, -0.1257, &Units::Imperial);
        assert!(result.is_ok(), "fetch_marine with imperial units failed: {result:?}");
        let marine = result.unwrap();
        assert_eq!(marine.hourly_units.wave_height, "ft",
            "imperial wave height unit should be ft");
        assert!(
            (marine.hourly.wave_height[0] - 3.9).abs() < 0.01,
            "unexpected wave height in ft: {}",
            marine.hourly.wave_height[0]
        );
        // Period and direction are unchanged between unit systems.
        assert!(
            (marine.hourly.wave_period[0] - 6.5).abs() < 0.01,
            "wave period should be unchanged: {}",
            marine.hourly.wave_period[0]
        );
    }

    #[test]
    fn test_marine_imperial_url_contains_length_unit_param() {
        // Verify that imperial units cause &length_unit=imperial to be appended.
        // The mock only matches when that substring is present in the URL.
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let marine_response =
            std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
                .expect("fixture marine_london_imperial.json");
        // Only match when the imperial parameter is present in the URL.
        mock.on_url_containing("length_unit=imperial", &marine_response);

        let args = MarineArgs {
            location: "london".to_string(),
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(
            result.is_ok(),
            "imperial URL param length_unit=imperial must be present: {result:?}"
        );
    }

    #[test]
    fn test_marine_metric_url_omits_unit_params() {
        // Verify the Units helper returns the correct marine query-string fragments.
        assert_eq!(Units::Metric.as_marine_query_params(), "");
        assert!(
            Units::Imperial.as_marine_query_params().contains("imperial"),
            "imperial marine params should mention imperial"
        );
    }

    #[test]
    fn test_marine_imperial_output_contains_ft_unit() {
        // Verify that text output produced from the imperial fixture contains
        // the expected unit string (ft) and the correct wave height.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body =
            std::fs::read_to_string("tests/fixtures/marine_london_imperial.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::text::format_marine(&display_name, &marine);
        assert!(output.contains("London"), "output should contain location");
        assert!(output.contains("ft"), "output should contain ft wave height unit");
        assert!(output.contains("3.9"), "output should contain wave height 3.9 ft");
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

        let output = crate::format::json::format_marine_json(&display_name, &marine).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_marine_metric_json_output_contains_m_unit() {
        // Verify that format_marine_json produces the correct metric unit string
        // (m) and wave height value when the underlying data comes from the
        // metric fixture — the symmetric counterpart to
        // test_marine_imperial_json_output_contains_ft_unit.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::json::format_marine_json(&display_name, &marine).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 3);
        assert_eq!(
            parsed["hours"][0]["wave_height_unit"].as_str().unwrap(),
            "m",
            "metric wave height unit in JSON should be m"
        );
        assert!(
            (parsed["hours"][0]["wave_height"].as_f64().unwrap() - 1.2).abs() < 0.001,
            "unexpected wave height in metric JSON output: {}",
            parsed["hours"][0]["wave_height"]
        );
        assert_eq!(
            parsed["hours"][0]["wave_period_unit"].as_str().unwrap(),
            "s",
            "wave period unit should be s in metric mode"
        );
        assert!(
            (parsed["hours"][0]["wave_period"].as_f64().unwrap() - 6.5).abs() < 0.001,
            "unexpected wave period in metric JSON output: {}",
            parsed["hours"][0]["wave_period"]
        );
    }

    #[test]
    fn test_marine_imperial_json_output_contains_ft_unit() {
        // Verify that format_marine_json produces the correct unit string (ft)
        // and wave height value when the underlying data comes from the imperial
        // fixture — closing the gap where marine JSON output was only tested
        // with metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body =
            std::fs::read_to_string("tests/fixtures/marine_london_imperial.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::json::format_marine_json(&display_name, &marine).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 3);
        assert_eq!(
            parsed["hours"][0]["wave_height_unit"].as_str().unwrap(),
            "ft",
            "imperial wave height unit in JSON should be ft"
        );
        assert!(
            (parsed["hours"][0]["wave_height"].as_f64().unwrap() - 3.9).abs() < 0.001,
            "unexpected wave height in imperial JSON output: {}",
            parsed["hours"][0]["wave_height"]
        );
        // Period and direction are unchanged between unit systems.
        assert_eq!(
            parsed["hours"][0]["wave_period_unit"].as_str().unwrap(),
            "s",
            "wave period unit should remain s in imperial mode"
        );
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
    fn test_marine_metric_csv_output_has_content() {
        // Verify that format_marine_csv produces the correct unit string (m),
        // wave height values (1.2, 1.1, 1.0), timestamps, and row count when
        // built from the metric fixture — the symmetric counterpart to
        // test_marine_imperial_csv_output_contains_ft_unit, closing the gap
        // where the marine metric CSV output path was only tested for header
        // field names and not actual data values.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::csv::format_marine_csv(&display_name, &marine);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 hour rows
        assert_eq!(lines.len(), 4, "expected header + 3 hour rows");
        assert!(
            lines[0].contains("wave_height_unit"),
            "CSV header should contain 'wave_height_unit'"
        );
        assert!(
            lines[0].contains("wave_period_unit"),
            "CSV header should contain 'wave_period_unit'"
        );
        assert!(
            output.contains(",m,"),
            "CSV output should contain m as wave height unit in metric mode"
        );
        assert!(
            lines[1].contains("1.2"),
            "first data row should contain wave height 1.2 m"
        );
        assert!(
            lines[2].contains("1.1"),
            "second data row should contain wave height 1.1 m"
        );
        // The CSV formatter uses {} (not {:.1}), so 1.0 is emitted as "1".
        assert!(
            lines[3].contains(",1,"),
            "third data row should contain wave height value 1 (emitted as 1 by the CSV formatter)"
        );
        assert!(
            lines[1].contains("6.5"),
            "first data row should contain wave period 6.5 s"
        );
        assert!(
            output.contains(",s,"),
            "CSV output should contain s as wave period unit"
        );
        assert!(
            lines[1].contains("2026-04-18T00:00"),
            "first data row should contain the first timestamp"
        );
        assert!(
            lines[2].contains("2026-04-18T01:00"),
            "second data row should contain the second timestamp"
        );
        assert!(
            lines[3].contains("2026-04-18T02:00"),
            "third data row should contain the third timestamp"
        );
    }

    #[test]
    fn test_marine_imperial_csv_output_contains_ft_unit() {
        // Verify that format_marine_csv produces the correct unit string (ft)
        // and wave height value when the underlying data comes from the imperial
        // fixture — closing the gap where marine CSV output was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body =
            std::fs::read_to_string("tests/fixtures/marine_london_imperial.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::csv::format_marine_csv(&display_name, &marine);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 hour rows
        assert_eq!(lines.len(), 4, "expected header + 3 hour rows");
        assert!(
            lines[0].contains("wave_height_unit"),
            "CSV header should contain 'wave_height_unit'"
        );
        assert!(
            output.contains("ft"),
            "CSV output should contain ft as wave height unit in imperial mode"
        );
        assert!(
            lines[1].contains("3.9"),
            "first data row should contain wave height 3.9 ft"
        );
        // Period and direction units are unchanged between unit systems.
        assert!(
            output.contains(",s,"),
            "CSV output should contain s as wave period unit"
        );
    }

    #[test]
    fn test_marine_table_output_has_separator() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::table::format_marine_table("London", &marine);
        assert!(output.contains('─'), "table output should have a separator line");
        assert!(output.contains("1.2"), "table output should contain wave height from fixture");
    }

    #[test]
    fn test_marine_metric_table_output_has_content() {
        // Verify that format_marine_table produces the expected location, column
        // headers (Time, Wave Ht, Period, Direction), all three timestamps, all
        // wave height values (1.2, 1.1, 1.0), the metric unit string (m), and a
        // separator line when built from the metric fixture — closing the gap
        // where the marine metric table output path had only a smoke test.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::table::format_marine_table(&display_name, &marine);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains('─'), "table output should contain separator");
        assert!(output.contains("Time"), "table output should contain 'Time' header");
        assert!(output.contains("Wave Ht"), "table output should contain 'Wave Ht' header");
        assert!(output.contains("Period"), "table output should contain 'Period' header");
        assert!(output.contains("Direction"), "table output should contain 'Direction' header");
        assert!(
            output.contains("2026-04-18T00:00"),
            "table output should contain first timestamp"
        );
        assert!(
            output.contains("2026-04-18T01:00"),
            "table output should contain second timestamp"
        );
        assert!(
            output.contains("2026-04-18T02:00"),
            "table output should contain third timestamp"
        );
        assert!(output.contains("1.2"), "table output should contain first wave height 1.2 m");
        assert!(output.contains("1.1"), "table output should contain second wave height 1.1 m");
        assert!(output.contains("1.0"), "table output should contain third wave height 1.0 m");
        assert!(
            output.contains(" m"),
            "table output should contain m as wave height unit"
        );
        assert!(
            output.contains(" s"),
            "table output should contain s as wave period unit"
        );
        assert!(output.contains("6.5"), "table output should contain first wave period 6.5 s");
        assert!(output.contains("240"), "table output should contain first wave direction 240");
    }

    #[test]
    fn test_marine_imperial_table_output_contains_ft_unit() {
        // Verify that format_marine_table produces the correct unit string (ft)
        // and wave height value when the underlying data comes from the imperial
        // fixture — closing the gap where marine table output was only tested
        // with metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let marine_body =
            std::fs::read_to_string("tests/fixtures/marine_london_imperial.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();

        let output = crate::format::table::format_marine_table(&display_name, &marine);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains('─'), "table output should have a separator line");
        assert!(
            output.contains("ft"),
            "table output should contain ft as wave height unit in imperial mode"
        );
        assert!(
            output.contains("3.9"),
            "table output should contain first wave height 3.9 ft"
        );
        // Period and direction units are unchanged between unit systems.
        assert!(
            output.contains(" s"),
            "table output should contain s as wave period unit"
        );
        assert!(
            output.contains("2026-04-18T00:00"),
            "table output should contain first timestamp from fixture"
        );
    }
}

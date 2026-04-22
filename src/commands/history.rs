use anyhow::{bail, Result};

use crate::cli::{HistoryArgs, Units};
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::ForecastResponse;

/// Validate that a date string is in YYYY-MM-DD format with a valid month
/// (01–12) and day (01–31).
///
/// Returns an error if the string doesn't match the expected format or if
/// the month or day value is out of the valid range.
fn validate_date(date: &str, field: &str) -> Result<()> {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3
        || parts[0].len() != 4
        || parts[1].len() != 2
        || parts[2].len() != 2
        || parts.iter().any(|p| !p.chars().all(|c| c.is_ascii_digit()))
    {
        bail!("Invalid {field} date '{date}': expected YYYY-MM-DD format");
    }

    let month: u8 = parts[1]
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid {field} date '{date}': month is not a valid number"))?;
    let day: u8 = parts[2]
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid {field} date '{date}': day is not a valid number"))?;

    if !(1..=12).contains(&month) {
        bail!("Invalid {field} date '{date}': month {month} is not in range 01–12");
    }
    if !(1..=31).contains(&day) {
        bail!("Invalid {field} date '{date}': day {day} is not in range 01–31");
    }

    Ok(())
}

/// Fetch historical daily weather for the given coordinates and date range.
///
/// Uses the Open-Meteo archive API to retrieve past weather observations.
/// The response shape is identical to the forecast API's daily data.
fn fetch_history(
    client: &dyn HttpClient,
    lat: f64,
    lon: f64,
    start_date: &str,
    end_date: &str,
    units: &Units,
) -> Result<ForecastResponse> {
    let unit_params = units.as_query_params();
    let url = format!(
        "https://archive-api.open-meteo.com/v1/archive\
         ?latitude={lat}&longitude={lon}\
         &start_date={start_date}&end_date={end_date}\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,wind_speed_10m_max\
         {unit_params}"
    );
    let body = client.get(&url)?;
    let history: ForecastResponse = serde_json::from_str(&body)?;
    Ok(history)
}

/// Run the `wx history` command.
pub fn run(client: &dyn HttpClient, args: &HistoryArgs) -> Result<()> {
    validate_date(&args.start, "start")?;
    validate_date(&args.end, "end")?;

    if args.start > args.end {
        bail!(
            "Start date '{}' must not be after end date '{}'",
            args.start,
            args.end
        );
    }

    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let history = fetch_history(client, lat, lon, &args.start, &args.end, &args.units)?;

    format::render_forecast(&display_name, &history, &args.format)?;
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

        let history_response = std::fs::read_to_string("tests/fixtures/history_london.json")
            .expect("fixture history_london.json");
        mock.on_url_containing("archive-api.open-meteo.com", &history_response);

        mock
    }

    fn mock_with_london_imperial() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let history_response =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json")
                .expect("fixture history_london_imperial.json");
        mock.on_url_containing("archive-api.open-meteo.com", &history_response);

        mock
    }

    // ── run() smoke tests ─────────────────────────────────────────────────────

    #[test]
    fn test_history_london_imperial_run_succeeds() {
        // Verify that run() with Units::Imperial completes successfully for all
        // four output formats — closing the gap where the history command's
        // run() was only smoke-tested with metric units and never exercised the
        // full pipeline (date validation → geocode → fetch_history with imperial
        // params → render) with imperial units.
        for format in [
            OutputFormat::Text,
            OutputFormat::Json,
            OutputFormat::Csv,
            OutputFormat::Table,
        ] {
            let mock = mock_with_london_imperial();
            let args = HistoryArgs {
                location: "london".to_string(),
                start: "2026-01-01".to_string(),
                end: "2026-01-03".to_string(),
                format,
                units: Units::Imperial,
            };
            let result = run(&mock, &args);
            assert!(
                result.is_ok(),
                "history run() with imperial units failed: {result:?}"
            );
        }
    }

    #[test]
    fn test_history_london_text() {
        let mock = mock_with_london();
        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Text,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "history command failed: {result:?}");
    }

    #[test]
    fn test_history_london_json_succeeds() {
        let mock = mock_with_london();
        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Json,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "JSON format should succeed: {result:?}");
    }

    #[test]
    fn test_history_london_csv_succeeds() {
        let mock = mock_with_london();
        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Csv,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "CSV format should succeed: {result:?}");
    }

    #[test]
    fn test_history_london_table_succeeds() {
        let mock = mock_with_london();
        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Table,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "table format should succeed: {result:?}");
    }

    #[test]
    fn test_history_london_table_output_has_content() {
        // Verify that format_forecast_table produces the expected location,
        // column headers, dates, and temperature values when built from the
        // history fixture — mirroring the analogous test in forecast.rs.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::table::format_forecast_table(&display_name, &history);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains("Date"), "table output should contain 'Date' header");
        assert!(output.contains("High"), "table output should contain 'High' header");
        assert!(output.contains("Low"), "table output should contain 'Low' header");
        assert!(output.contains("2026-01-01"), "table output should contain first date");
        assert!(output.contains("2026-01-02"), "table output should contain second date");
        assert!(output.contains("2026-01-03"), "table output should contain third date");
        assert!(output.contains("8.1"), "table output should contain max temperature 8.1");
        assert!(output.contains("2.3"), "table output should contain min temperature 2.3");
        assert!(output.contains("°C"), "table output should contain temperature unit");
        assert!(output.contains('─'), "table output should contain separator");
    }

    // ── output content tests ──────────────────────────────────────────────────

    #[test]
    fn test_history_london_text_output_contains_location_and_dates() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::text::format_forecast(&display_name, &history);
        assert!(output.contains("London"), "output should contain location");
        assert!(output.contains("2026-01-01"), "output should contain start date");
        assert!(output.contains("2026-01-03"), "output should contain end date");
        assert!(output.contains("8.1"), "output should contain max temperature");
        assert!(output.contains("°C"), "output should contain temperature unit");
    }

    #[test]
    fn test_history_london_json_output_is_valid_json() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &history).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 8.1).abs() < 0.001,
            "unexpected temperature_max in JSON output"
        );
    }

    #[test]
    fn test_history_imperial_csv_output_contains_imperial_units() {
        // Verify that format_forecast_csv produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture —
        // closing the gap where history's CSV output path was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::csv::format_forecast_csv(&display_name, &history);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        assert!(lines[0].contains("date"), "header should contain 'date'");
        assert!(lines[1].contains("2026-01-01"), "first data row should contain start date");
        assert!(
            lines[1].contains("46.6"),
            "first data row should contain imperial max temp 46.6"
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
            output.contains("inch"),
            "CSV output should contain inch precipitation unit"
        );
    }

    #[test]
    fn test_history_london_csv_output_is_valid_csv() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::csv::format_forecast_csv(&display_name, &history);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        assert!(lines[0].contains("date"), "header should contain 'date'");
        assert!(lines[1].contains("2026-01-01"), "first data row should contain start date");
        assert!(lines[1].contains("8.1"), "first data row should contain max temp");
    }

    #[test]
    fn test_history_imperial_json_output_contains_imperial_units() {
        // Verify that format_forecast_json produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &history).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 46.6).abs() < 0.001,
            "unexpected temperature_max in imperial JSON output"
        );
        assert_eq!(
            parsed["days"][0]["temperature_unit"].as_str().unwrap(),
            "\u{b0}F",
            "temperature unit should be °F"
        );
        assert_eq!(
            parsed["days"][0]["wind_speed_unit"].as_str().unwrap(),
            "mp/h",
            "wind speed unit should be mp/h"
        );
        assert_eq!(
            parsed["days"][0]["precipitation_unit"].as_str().unwrap(),
            "inch",
            "precipitation unit should be inch"
        );
    }

    #[test]
    fn test_history_metric_json_output_contains_metric_units() {
        // Verify that format_forecast_json produces correct metric field values
        // and unit strings (°C, km/h, mm) when the underlying data comes from
        // the metric fixture — the symmetric counterpart to
        // test_history_imperial_json_output_contains_imperial_units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &history).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 8.1).abs() < 0.001,
            "unexpected temperature_max in metric JSON output"
        );
        assert_eq!(
            parsed["days"][0]["temperature_unit"].as_str().unwrap(),
            "\u{b0}C",
            "temperature unit should be °C for metric"
        );
        assert_eq!(
            parsed["days"][0]["wind_speed_unit"].as_str().unwrap(),
            "km/h",
            "wind speed unit should be km/h for metric"
        );
        assert_eq!(
            parsed["days"][0]["precipitation_unit"].as_str().unwrap(),
            "mm",
            "precipitation unit should be mm for metric"
        );
    }

    // ── URL and API parameter tests ───────────────────────────────────────────

    #[test]
    fn test_history_url_uses_archive_api() {
        // The mock only responds to archive-api.open-meteo.com, so if the wrong
        // URL is built the call fails — proving the command targets the archive API.
        let mock = mock_with_london();
        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Text,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(
            result.is_ok(),
            "history must use archive-api.open-meteo.com: {result:?}"
        );
    }

    #[test]
    fn test_history_metric_url_omits_unit_params() {
        // Directly verify the Units helper returns the correct query-string
        // fragments for the history command: metric produces no extra params,
        // imperial produces the fahrenheit/mph/inch params.
        assert_eq!(Units::Metric.as_query_params(), "");
        assert!(
            Units::Imperial.as_query_params().contains("fahrenheit"),
            "imperial params should mention fahrenheit"
        );
    }

    #[test]
    fn test_history_imperial_url_contains_unit_params() {
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let history_response =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json")
                .expect("fixture history_london_imperial.json");
        // Only match when the imperial parameters are present in the URL.
        mock.on_url_containing("temperature_unit=fahrenheit", &history_response);

        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(
            result.is_ok(),
            "imperial URL params must be present in history request: {result:?}"
        );
    }

    #[test]
    fn test_history_imperial_table_output_contains_imperial_units() {
        // Verify that format_forecast_table produces the correct unit strings
        // (°F, mp/h, inch) and temperature values when the underlying data
        // comes from the imperial fixture — closing the gap where history's
        // table output path was only tested with metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::table::format_forecast_table(&display_name, &history);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains('─'), "table output should contain separator");
        assert!(output.contains("Date"), "table output should contain 'Date' header");
        assert!(output.contains("High"), "table output should contain 'High' header");
        assert!(output.contains("Low"), "table output should contain 'Low' header");
        assert!(output.contains("2026-01-01"), "table output should contain first date");
        assert!(output.contains("2026-01-02"), "table output should contain second date");
        assert!(output.contains("2026-01-03"), "table output should contain third date");
        assert!(
            output.contains("\u{b0}F"),
            "table output should contain °F temperature unit"
        );
        assert!(
            output.contains("mp/h"),
            "table output should contain mp/h wind unit"
        );
        assert!(
            output.contains("inch"),
            "table output should contain inch precipitation unit"
        );
        assert!(
            output.contains("46.6"),
            "table output should contain first day max temperature in °F"
        );
        assert!(
            output.contains("36.1"),
            "table output should contain first day min temperature in °F"
        );
    }

    #[test]
    fn test_history_imperial_output_contains_imperial_units() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let history_body =
            std::fs::read_to_string("tests/fixtures/history_london_imperial.json").unwrap();
        let history: ForecastResponse = serde_json::from_str(&history_body).unwrap();

        let output = crate::format::text::format_forecast(&display_name, &history);
        assert!(output.contains("London"), "output should contain location");
        assert!(output.contains("°F"), "output should contain °F temperature unit");
        assert!(output.contains("mp/h"), "output should contain mp/h wind unit");
        assert!(output.contains("inch"), "output should contain inch precipitation unit");
        assert!(output.contains("46.6"), "output should contain first day max temperature in °F");
    }

    // ── fetch_history unit tests ──────────────────────────────────────────────

    #[test]
    fn test_fetch_history_london() {
        let mock = mock_with_london();
        let result = fetch_history(&mock, 51.5085, -0.1257, "2026-01-01", "2026-01-03", &Units::Metric);
        assert!(result.is_ok(), "fetch_history failed: {result:?}");
        let history = result.unwrap();
        assert_eq!(history.daily.time.len(), 3, "expected 3 history days");
        assert_eq!(history.daily.time[0], "2026-01-01");
        assert!(
            (history.daily.temperature_2m_max[0] - 8.1).abs() < 0.01,
            "unexpected max temperature: {}",
            history.daily.temperature_2m_max[0]
        );
        assert_eq!(history.daily_units.temperature_2m_max, "°C");
    }

    #[test]
    fn test_fetch_history_london_imperial() {
        let mock = mock_with_london_imperial();
        let result =
            fetch_history(&mock, 51.5085, -0.1257, "2026-01-01", "2026-01-03", &Units::Imperial);
        assert!(result.is_ok(), "fetch_history with imperial units failed: {result:?}");
        let history = result.unwrap();
        assert_eq!(history.daily.time.len(), 3, "expected 3 history days");
        assert!(
            (history.daily.temperature_2m_max[0] - 46.6).abs() < 0.01,
            "unexpected °F max temperature: {}",
            history.daily.temperature_2m_max[0]
        );
        assert_eq!(history.daily_units.temperature_2m_max, "°F");
        assert_eq!(history.daily_units.wind_speed_10m_max, "mp/h");
        assert_eq!(history.daily_units.precipitation_sum, "inch");
    }

    // ── date validation tests ─────────────────────────────────────────────────

    #[test]
    fn test_valid_date_passes_validation() {
        assert!(validate_date("2026-01-01", "start").is_ok());
        assert!(validate_date("2026-12-31", "end").is_ok());
    }

    #[test]
    fn test_invalid_date_format_returns_error() {
        assert!(validate_date("01-01-2026", "start").is_err());
        assert!(validate_date("2026/01/01", "start").is_err());
        assert!(validate_date("20260101", "start").is_err());
        assert!(validate_date("not-a-date", "start").is_err());
    }

    #[test]
    fn test_invalid_date_error_message_mentions_field() {
        let err = validate_date("baddate", "start").unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("start"),
            "error should mention the field name 'start', got: {msg}"
        );
    }

    #[test]
    fn test_month_zero_is_invalid() {
        let result = validate_date("2026-00-15", "start");
        assert!(result.is_err(), "month 00 should be rejected");
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("month"), "error should mention 'month', got: {msg}");
    }

    #[test]
    fn test_month_thirteen_is_invalid() {
        let result = validate_date("2026-13-01", "end");
        assert!(result.is_err(), "month 13 should be rejected");
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("month"), "error should mention 'month', got: {msg}");
        assert!(msg.contains("end"), "error should mention the field name 'end', got: {msg}");
    }

    #[test]
    fn test_day_zero_is_invalid() {
        let result = validate_date("2026-06-00", "start");
        assert!(result.is_err(), "day 00 should be rejected");
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("day"), "error should mention 'day', got: {msg}");
    }

    #[test]
    fn test_day_thirty_two_is_invalid() {
        let result = validate_date("2026-06-32", "end");
        assert!(result.is_err(), "day 32 should be rejected");
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("day"), "error should mention 'day', got: {msg}");
    }

    #[test]
    fn test_boundary_month_and_day_values_are_valid() {
        // First and last valid month, arbitrary valid day
        assert!(validate_date("2026-01-15", "start").is_ok(), "month 01 should be valid");
        assert!(validate_date("2026-12-15", "end").is_ok(), "month 12 should be valid");
        // First and last valid day of month
        assert!(validate_date("2026-06-01", "start").is_ok(), "day 01 should be valid");
        assert!(validate_date("2026-01-31", "end").is_ok(), "day 31 should be valid");
    }

    #[test]
    fn test_start_after_end_returns_error() {
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let args = HistoryArgs {
            location: "london".to_string(),
            start: "2026-01-10".to_string(),
            end: "2026-01-01".to_string(),
            format: OutputFormat::Text,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_err(), "start after end should return an error");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Start date"),
            "error should mention 'Start date', got: {msg}"
        );
    }

    #[test]
    fn test_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = HistoryArgs {
            location: "atlantis".to_string(),
            start: "2026-01-01".to_string(),
            end: "2026-01-03".to_string(),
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

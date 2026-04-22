use anyhow::Result;

use crate::cli::{ForecastArgs, Units};
use crate::client::HttpClient;
use crate::format;
use crate::geocode::geocode;
use crate::types::ForecastResponse;

/// Fetch daily forecast for the given coordinates.
///
/// Requests `days` days of data with temperature, weather code,
/// precipitation, and wind speed.
fn fetch_forecast(
    client: &dyn HttpClient,
    lat: f64,
    lon: f64,
    days: u8,
    units: &Units,
) -> Result<ForecastResponse> {
    let unit_params = units.as_query_params();
    let url = format!(
        "https://api.open-meteo.com/v1/forecast\
         ?latitude={lat}&longitude={lon}\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,wind_speed_10m_max\
         &forecast_days={days}{unit_params}"
    );
    let body = client.get(&url)?;
    let forecast: ForecastResponse = serde_json::from_str(&body)?;
    Ok(forecast)
}

/// Run the `wx forecast` command.
pub fn run(client: &dyn HttpClient, args: &ForecastArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let forecast = fetch_forecast(client, lat, lon, args.days, &args.units)?;

    format::render_forecast(&display_name, &forecast, &args.format)?;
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
            units: Units::Metric,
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

    #[test]
    fn test_forecast_london_json_succeeds() {
        let mock = mock_with_london();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Json,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "JSON format should succeed: {result:?}");
    }

    #[test]
    fn test_forecast_london_json_output_is_valid_json() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body = std::fs::read_to_string("tests/fixtures/forecast_london.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &forecast).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 17.4).abs() < 0.001,
            "unexpected temperature_max in JSON output"
        );
    }

    #[test]
    fn test_forecast_london_csv_succeeds() {
        let mock = mock_with_london();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Csv,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "CSV format should succeed: {result:?}");
    }

    #[test]
    fn test_forecast_london_csv_output_is_valid_csv() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body = std::fs::read_to_string("tests/fixtures/forecast_london.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::csv::format_forecast_csv(&display_name, &forecast);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        assert!(lines[0].contains("date"), "header should contain 'date'");
        assert!(lines[1].contains("17.4"), "first data row should contain max temp");
        assert!(lines[1].contains("2026-04-18"), "first data row should contain first date");
    }

    #[test]
    fn test_forecast_london_table_succeeds() {
        let mock = mock_with_london();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Table,
            units: Units::Metric,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "Table format should succeed: {result:?}");
    }

    #[test]
    fn test_forecast_london_table_output_has_header_and_rows() {
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::table::format_forecast_table(&display_name, &forecast);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains("Date"), "table output should contain 'Date' header");
        assert!(output.contains("2026-04-18"), "table output should contain first date");
        assert!(output.contains("17.4"), "table output should contain max temperature");
        assert!(output.contains('─'), "table output should contain separator");
    }

    #[test]
    fn test_fetch_forecast_london() {
        let mock = mock_with_london();
        let result = fetch_forecast(&mock, 51.5085, -0.1257, 3, &Units::Metric);
        assert!(result.is_ok(), "fetch_forecast failed: {result:?}");
        let forecast = result.unwrap();
        assert_eq!(forecast.daily.time.len(), 3, "expected 3 forecast days");
        assert_eq!(forecast.daily.time[0], "2026-04-18");
        assert!(
            (forecast.daily.temperature_2m_max[0] - 17.4).abs() < 0.01,
            "unexpected max temperature"
        );
    }

    fn mock_with_london_imperial() -> MockHttpClient {
        let mut mock = MockHttpClient::new();

        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let forecast_response =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
                .expect("fixture forecast_london_imperial.json");
        mock.on_url_containing("api.open-meteo.com/v1/forecast", &forecast_response);

        mock
    }

    #[test]
    fn test_forecast_london_imperial_succeeds() {
        let mock = mock_with_london_imperial();
        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "imperial forecast should succeed: {result:?}");
    }

    #[test]
    fn test_forecast_imperial_url_contains_unit_params() {
        // Verify that imperial units cause the correct query params to be appended.
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let forecast_response =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
                .expect("fixture forecast_london_imperial.json");
        // Only match when the imperial parameters are present in the URL.
        mock.on_url_containing("temperature_unit=fahrenheit", &forecast_response);

        let args = ForecastArgs {
            location: "london".to_string(),
            days: 3,
            format: OutputFormat::Text,
            units: Units::Imperial,
        };
        let result = run(&mock, &args);
        assert!(
            result.is_ok(),
            "imperial URL params must be present in forecast request: {result:?}"
        );
    }

    #[test]
    fn test_fetch_forecast_london_imperial() {
        let mock = mock_with_london_imperial();
        let result = fetch_forecast(&mock, 51.5085, -0.1257, 3, &Units::Imperial);
        assert!(result.is_ok(), "fetch_forecast with imperial units failed: {result:?}");
        let forecast = result.unwrap();
        assert_eq!(forecast.daily.time.len(), 3, "expected 3 forecast days");
        assert!(
            (forecast.daily.temperature_2m_max[0] - 63.3).abs() < 0.01,
            "unexpected \u{b0}F max temperature: {}",
            forecast.daily.temperature_2m_max[0]
        );
        assert_eq!(forecast.daily_units.temperature_2m_max, "\u{b0}F");
        assert_eq!(forecast.daily_units.wind_speed_10m_max, "mp/h");
        assert_eq!(forecast.daily_units.precipitation_sum, "inch");
    }

    #[test]
    fn test_forecast_metric_url_omits_unit_params() {
        // Directly verify the Units helper returns the correct query-string fragments.
        assert_eq!(Units::Metric.as_query_params(), "");
        assert!(
            Units::Imperial.as_query_params().contains("fahrenheit"),
            "imperial params should mention fahrenheit"
        );
    }

    #[test]
    fn test_forecast_imperial_output_contains_imperial_units() {
        // Verify that text output produced from an imperial fixture contains
        // the expected imperial unit strings (°F, mp/h, inch).
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::text::format_forecast(&display_name, &forecast);
        assert!(output.contains("London"), "output should contain location");
        assert!(output.contains("\u{b0}F"), "output should contain °F temperature unit");
        assert!(output.contains("mp/h"), "output should contain mp/h wind unit");
        assert!(output.contains("inch"), "output should contain inch precipitation unit");
        assert!(output.contains("63.3"), "output should contain first day max temperature in °F");
        assert!(output.contains("2026-04-18"), "output should contain first date");
    }

    #[test]
    fn test_forecast_imperial_csv_output_contains_imperial_units() {
        // Verify that format_forecast_csv produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture —
        // closing the gap where forecast's CSV output path was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::csv::format_forecast_csv(&display_name, &forecast);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        assert!(lines[0].contains("date"), "header should contain 'date'");
        assert!(
            lines[1].contains("2026-04-18"),
            "first data row should contain first date"
        );
        assert!(
            lines[1].contains("63.3"),
            "first data row should contain imperial max temp 63.3"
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
    fn test_forecast_imperial_table_output_contains_imperial_units() {
        // Verify that format_forecast_table produces the correct unit strings
        // (°F, mp/h, inch) and temperature values when the underlying data
        // comes from the imperial fixture — closing the gap where forecast's
        // table output path was only tested with metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::table::format_forecast_table(&display_name, &forecast);
        assert!(output.contains("London"), "table output should contain location");
        assert!(output.contains('─'), "table output should contain separator");
        assert!(output.contains("Date"), "table output should contain 'Date' header");
        assert!(output.contains("High"), "table output should contain 'High' header");
        assert!(output.contains("Low"), "table output should contain 'Low' header");
        assert!(
            output.contains("2026-04-18"),
            "table output should contain first date"
        );
        assert!(
            output.contains("2026-04-19"),
            "table output should contain second date"
        );
        assert!(
            output.contains("2026-04-20"),
            "table output should contain third date"
        );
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
            output.contains("63.3"),
            "table output should contain first day max temperature in °F"
        );
        assert!(
            output.contains("48.6"),
            "table output should contain first day min temperature in °F"
        );
    }

    #[test]
    fn test_forecast_imperial_json_output_contains_imperial_units() {
        // Verify that format_forecast_json produces correct field values and
        // unit strings when the underlying data comes from the imperial fixture —
        // closing the gap where forecast's JSON output path was only tested with
        // metric units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &forecast).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 63.3).abs() < 0.001,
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
    fn test_forecast_metric_json_output_contains_metric_units() {
        // Verify that format_forecast_json produces correct metric field values
        // and unit strings when the underlying data comes from the metric
        // fixture — the symmetric counterpart to
        // test_forecast_imperial_json_output_contains_imperial_units.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let forecast_body =
            std::fs::read_to_string("tests/fixtures/forecast_london.json").unwrap();
        let forecast: crate::types::ForecastResponse =
            serde_json::from_str(&forecast_body).unwrap();

        let output = crate::format::json::format_forecast_json(&display_name, &forecast).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(parsed["location"].as_str().unwrap(), display_name);
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 17.4).abs() < 0.001,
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
}

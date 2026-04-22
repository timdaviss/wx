use anyhow::Result;

use crate::cli::MarineArgs;
use crate::client::HttpClient;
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

/// Format marine conditions as human-readable text.
fn format_marine(location: &str, marine: &MarineResponse) -> String {
    let mut out = format!("Marine Conditions — {location}\n");
    out.push_str(&format!(
        "{:<20} {:>8} {:>8} {:>10}\n",
        "Time", "Wave Ht", "Period", "Direction"
    ));
    out.push_str(&format!(
        "{:<20} {:>8} {:>8} {:>10}\n",
        "----",
        marine.hourly_units.wave_height,
        marine.hourly_units.wave_period,
        marine.hourly_units.wave_direction,
    ));
    for i in 0..marine.hourly.time.len() {
        out.push_str(&format!(
            "{:<20} {:>8.1} {:>8.1} {:>10.0}\n",
            marine.hourly.time[i],
            marine.hourly.wave_height[i],
            marine.hourly.wave_period[i],
            marine.hourly.wave_direction[i],
        ));
    }
    out
}

/// Run the `wx marine` command.
pub fn run(client: &dyn HttpClient, args: &MarineArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let marine = fetch_marine(client, lat, lon)?;
    print!("{}", format_marine(&display_name, &marine));
    Ok(())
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

        let marine_response = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        mock.on_url_containing("marine-api.open-meteo.com", &marine_response);

        mock
    }

    // ── run() smoke tests ─────────────────────────────────────────────────────

    #[test]
    fn test_marine_london_succeeds() {
        let mock = mock_with_london();
        let args = MarineArgs {
            location: "london".to_string(),
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "marine command failed: {result:?}");
    }

    #[test]
    fn test_marine_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = MarineArgs {
            location: "atlantis".to_string(),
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

    // ── format_marine tests ───────────────────────────────────────────────────

    #[test]
    fn test_format_marine_contains_location() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London, England, United Kingdom", &marine);
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_format_marine_contains_wave_height() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London", &marine);
        assert!(output.contains("1.2"), "output should contain wave height 1.2");
    }

    #[test]
    fn test_format_marine_contains_wave_period() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London", &marine);
        assert!(output.contains("6.5"), "output should contain wave period 6.5");
    }

    #[test]
    fn test_format_marine_contains_timestamp() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London", &marine);
        assert!(
            output.contains("2026-04-18T00:00"),
            "output should contain first timestamp"
        );
    }

    #[test]
    fn test_format_marine_contains_units_header() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London", &marine);
        assert!(output.contains('m'), "output should include wave height unit m");
        assert!(output.contains('s'), "output should include wave period unit s");
    }

    #[test]
    fn test_format_marine_row_count() {
        let marine_body = std::fs::read_to_string("tests/fixtures/marine_london.json").unwrap();
        let marine: MarineResponse = serde_json::from_str(&marine_body).unwrap();
        let output = format_marine("London", &marine);
        // header line + units line + 3 data rows + trailing newline
        let lines: Vec<&str> = output.lines().collect();
        // 1 title + 1 column header + 1 units row + 3 data rows = 6
        assert_eq!(lines.len(), 6, "expected 6 lines, got:\n{output}");
    }
}

use anyhow::Result;

use crate::cli::AirArgs;
use crate::client::HttpClient;
use crate::geocode::geocode;
use crate::types::{AirQualityResponse, us_aqi_category};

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

/// Format an air quality response as human-readable text.
fn format_air_quality(location: &str, air: &AirQualityResponse) -> String {
    let category = us_aqi_category(air.current.us_aqi);
    format!(
        "Air Quality — {location} ({})\n\
         PM2.5:        {:.1} {}\n\
         PM10:         {:.1} {}\n\
         US AQI:       {} ({})\n\
         European AQI: {}\n",
        air.current.time,
        air.current.pm2_5,
        air.current_units.pm2_5,
        air.current.pm10,
        air.current_units.pm10,
        air.current.us_aqi,
        category,
        air.current.european_aqi,
    )
}

/// Run the `wx air` command.
pub fn run(client: &dyn HttpClient, args: &AirArgs) -> Result<()> {
    let (display_name, lat, lon) = geocode(client, &args.location)?;
    let air = fetch_air_quality(client, lat, lon)?;
    print!("{}", format_air_quality(&display_name, &air));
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
        };
        let result = run(&mock, &args);
        assert!(result.is_ok(), "air command failed: {result:?}");
    }

    #[test]
    fn test_air_location_not_found_error() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let args = AirArgs {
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

    // ── format_air_quality tests ──────────────────────────────────────────────

    #[test]
    fn test_format_air_quality_contains_location() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = format_air_quality("London, England, United Kingdom", &air);
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_format_air_quality_contains_pm_values() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = format_air_quality("London", &air);
        assert!(output.contains("8.2"), "output should contain PM2.5 value");
        assert!(output.contains("14.7"), "output should contain PM10 value");
        assert!(output.contains("μg/m³"), "output should contain concentration unit");
    }

    #[test]
    fn test_format_air_quality_contains_aqi_and_category() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = format_air_quality("London", &air);
        assert!(output.contains("35"), "output should contain US AQI value");
        assert!(output.contains("Good"), "output should contain AQI category 'Good'");
        assert!(output.contains("22"), "output should contain European AQI value");
    }

    #[test]
    fn test_format_air_quality_contains_timestamp() {
        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json").unwrap();
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();
        let output = format_air_quality("London", &air);
        assert!(output.contains("2026-04-18T18:00"), "output should contain measurement time");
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

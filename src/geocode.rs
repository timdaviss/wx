use anyhow::{bail, Result};

use crate::client::HttpClient;
use crate::types::GeocodingResponse;

/// Resolve a location name to a display name and coordinates via
/// the Open-Meteo geocoding API.
///
/// Returns `(display_name, latitude, longitude)` for the best match,
/// or an error when no results are found.
pub fn geocode(client: &dyn HttpClient, location: &str) -> Result<(String, f64, f64)> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        url_encode(location)
    );
    let body = client.get(&url)?;
    let geo: GeocodingResponse = serde_json::from_str(&body)?;

    match geo.results.first() {
        Some(result) => Ok((result.display_name(), result.latitude, result.longitude)),
        None => bail!("Location not found: {location}"),
    }
}

/// Minimal percent-encoding for location query strings.
///
/// Encodes spaces, ampersands, and question marks — the characters most
/// likely to appear in place names and break a URL.  Full RFC 3986
/// encoding is not required because Open-Meteo is lenient about the
/// remaining characters.
pub fn url_encode(s: &str) -> String {
    s.replace(' ', "%20")
        .replace('&', "%26")
        .replace('?', "%3F")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::MockHttpClient;

    // ── url_encode ────────────────────────────────────────────────────────────

    #[test]
    fn test_url_encode_plain_text() {
        assert_eq!(url_encode("london"), "london");
    }

    #[test]
    fn test_url_encode_space() {
        assert_eq!(url_encode("new york"), "new%20york");
    }

    #[test]
    fn test_url_encode_multiple_spaces() {
        assert_eq!(url_encode("los angeles ca"), "los%20angeles%20ca");
    }

    #[test]
    fn test_url_encode_ampersand() {
        assert_eq!(url_encode("fish&chips"), "fish%26chips");
    }

    #[test]
    fn test_url_encode_question_mark() {
        assert_eq!(url_encode("what?town"), "what%3Ftown");
    }

    #[test]
    fn test_url_encode_all_special_chars() {
        assert_eq!(url_encode("a b&c?d"), "a%20b%26c%3Fd");
    }

    // ── geocode ───────────────────────────────────────────────────────────────

    #[test]
    fn test_geocode_london() {
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        mock.on_url_containing("geocoding-api.open-meteo.com", &geo_response);

        let (name, lat, lon) = geocode(&mock, "london").unwrap();
        assert!(name.contains("London"), "display name should contain London");
        assert!((lat - 51.5085).abs() < 0.01, "unexpected latitude: {lat}");
        assert!((lon - (-0.1257)).abs() < 0.01, "unexpected longitude: {lon}");
    }

    #[test]
    fn test_geocode_location_not_found() {
        let mut mock = MockHttpClient::new();
        mock.on_url_containing("geocoding-api.open-meteo.com", r#"{"results":[]}"#);

        let result = geocode(&mock, "atlantis");
        assert!(result.is_err(), "expected error for unknown location");
        let msg = result.unwrap_err().to_string();
        assert!(
            msg.contains("Location not found"),
            "error should mention 'Location not found', got: {msg}"
        );
    }

    #[test]
    fn test_geocode_url_encodes_location() {
        // A multi-word location should have spaces encoded in the URL.
        let mut mock = MockHttpClient::new();
        let geo_response = std::fs::read_to_string("tests/fixtures/geocode_london.json")
            .expect("fixture geocode_london.json");
        // Register a pattern that only matches if the space was encoded.
        mock.on_url_containing("name=New%20York", &geo_response);

        // The mock only returns data when "%20" is in the URL, proving
        // that geocode() calls url_encode() before building the URL.
        let result = geocode(&mock, "New York");
        assert!(
            result.is_ok(),
            "geocode should URL-encode the location name; got: {result:?}"
        );
    }
}

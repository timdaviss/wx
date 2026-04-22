use serde::{Deserialize, Serialize};

/// Response from Open-Meteo geocoding API.
#[derive(Debug, Deserialize, Serialize)]
pub struct GeocodingResponse {
    #[serde(default)]
    pub results: Vec<GeocodingResult>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeocodingResult {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country: Option<String>,
    pub admin1: Option<String>,
}

impl GeocodingResult {
    /// Human-readable display name, e.g. "London, England, United Kingdom"
    pub fn display_name(&self) -> String {
        let mut parts = vec![self.name.clone()];
        if let Some(ref admin) = self.admin1 {
            parts.push(admin.clone());
        }
        if let Some(ref country) = self.country {
            parts.push(country.clone());
        }
        parts.join(", ")
    }
}

/// Response from Open-Meteo current weather endpoint.
#[derive(Debug, Deserialize, Serialize)]
pub struct CurrentWeatherResponse {
    pub current: CurrentWeather,
    pub current_units: CurrentWeatherUnits,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CurrentWeather {
    pub temperature_2m: f64,
    pub weather_code: i32,
    pub wind_speed_10m: f64,
    pub relative_humidity_2m: f64,
    pub time: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CurrentWeatherUnits {
    pub temperature_2m: String,
    pub wind_speed_10m: String,
    pub relative_humidity_2m: String,
}

/// Map WMO weather codes to human-readable descriptions.
pub fn weather_description(code: i32) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 => "Fog",
        48 => "Depositing rime fog",
        51 => "Light drizzle",
        53 => "Moderate drizzle",
        55 => "Dense drizzle",
        56 => "Light freezing drizzle",
        57 => "Dense freezing drizzle",
        61 => "Slight rain",
        63 => "Moderate rain",
        65 => "Heavy rain",
        66 => "Light freezing rain",
        67 => "Heavy freezing rain",
        71 => "Slight snow",
        73 => "Moderate snow",
        75 => "Heavy snow",
        77 => "Snow grains",
        80 => "Slight rain showers",
        81 => "Moderate rain showers",
        82 => "Violent rain showers",
        85 => "Slight snow showers",
        86 => "Heavy snow showers",
        95 => "Thunderstorm",
        96 => "Thunderstorm with slight hail",
        99 => "Thunderstorm with heavy hail",
        _ => "Unknown",
    }
}

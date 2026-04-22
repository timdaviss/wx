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

/// Response from Open-Meteo daily forecast endpoint.
#[derive(Debug, Deserialize, Serialize)]
pub struct ForecastResponse {
    pub daily: DailyWeather,
    pub daily_units: DailyWeatherUnits,
}

/// Per-day forecast data returned by Open-Meteo.
///
/// Each field is a parallel array indexed by day.
#[derive(Debug, Deserialize, Serialize)]
pub struct DailyWeather {
    /// ISO 8601 date strings, one per forecast day (e.g. "2026-04-18").
    pub time: Vec<String>,
    /// WMO weather interpretation codes, one per day.
    pub weather_code: Vec<i32>,
    /// Daily maximum temperature at 2 m, one per day.
    pub temperature_2m_max: Vec<f64>,
    /// Daily minimum temperature at 2 m, one per day.
    pub temperature_2m_min: Vec<f64>,
    /// Total precipitation sum, one per day (mm or inch depending on units).
    pub precipitation_sum: Vec<f64>,
    /// Maximum wind speed at 10 m, one per day.
    pub wind_speed_10m_max: Vec<f64>,
}

/// A single day's worth of forecast data, produced by [`DailyWeather::days`].
pub struct DayRecord<'a> {
    pub date: &'a str,
    pub weather_code: i32,
    pub temperature_2m_max: f64,
    pub temperature_2m_min: f64,
    pub precipitation_sum: f64,
    pub wind_speed_10m_max: f64,
}

impl DailyWeather {
    /// Iterate over the parallel day arrays as [`DayRecord`]s.
    ///
    /// Callers no longer need to hand-write the five-level `.zip()` chain.
    ///
    /// # Examples
    ///
    /// ```
    /// # use wx::types::{DailyWeather, DailyWeatherUnits, ForecastResponse};
    /// let daily = DailyWeather {
    ///     time: vec!["2026-04-18".to_string()],
    ///     weather_code: vec![2],
    ///     temperature_2m_max: vec![17.4],
    ///     temperature_2m_min: vec![9.2],
    ///     precipitation_sum: vec![0.0],
    ///     wind_speed_10m_max: vec![18.5],
    /// };
    /// let days: Vec<_> = daily.days().collect();
    /// assert_eq!(days[0].date, "2026-04-18");
    /// assert_eq!(days[0].weather_code, 2);
    /// ```
    pub fn days(&self) -> impl Iterator<Item = DayRecord<'_>> {
        self.time.iter()
            .zip(self.weather_code.iter())
            .zip(self.temperature_2m_max.iter())
            .zip(self.temperature_2m_min.iter())
            .zip(self.precipitation_sum.iter())
            .zip(self.wind_speed_10m_max.iter())
            .map(|(((((date, &weather_code), &temperature_2m_max), &temperature_2m_min), &precipitation_sum), &wind_speed_10m_max)| {
                DayRecord {
                    date: date.as_str(),
                    weather_code,
                    temperature_2m_max,
                    temperature_2m_min,
                    precipitation_sum,
                    wind_speed_10m_max,
                }
            })
    }
}

/// Unit strings for the daily forecast fields.
#[derive(Debug, Deserialize, Serialize)]
pub struct DailyWeatherUnits {
    pub temperature_2m_max: String,
    pub temperature_2m_min: String,
    pub precipitation_sum: String,
    pub wind_speed_10m_max: String,
}

/// Response from Open-Meteo air quality endpoint.
#[derive(Debug, Deserialize, Serialize)]
pub struct AirQualityResponse {
    pub current: AirQualityCurrent,
    pub current_units: AirQualityUnits,
}

/// Instantaneous air quality measurements.
#[derive(Debug, Deserialize, Serialize)]
pub struct AirQualityCurrent {
    /// ISO 8601 datetime string of the measurement.
    pub time: String,
    /// PM2.5 concentration (μg/m³).
    pub pm2_5: f64,
    /// PM10 concentration (μg/m³).
    pub pm10: f64,
    /// US Air Quality Index (0–500).
    pub us_aqi: i32,
    /// European Air Quality Index (0–500).
    pub european_aqi: i32,
}

/// Unit strings for the air quality fields.
#[derive(Debug, Deserialize, Serialize)]
pub struct AirQualityUnits {
    pub pm2_5: String,
    pub pm10: String,
    pub us_aqi: String,
    pub european_aqi: String,
}

/// Classify a US AQI value into a human-readable category.
///
/// Categories follow the EPA's six-tier scale.
pub fn us_aqi_category(aqi: i32) -> &'static str {
    match aqi {
        0..=50 => "Good",
        51..=100 => "Moderate",
        101..=150 => "Unhealthy for Sensitive Groups",
        151..=200 => "Unhealthy",
        201..=300 => "Very Unhealthy",
        _ => "Hazardous",
    }
}

/// Response from Open-Meteo marine API.
#[derive(Debug, Deserialize, Serialize)]
pub struct MarineResponse {
    pub hourly: MarineHourly,
    pub hourly_units: MarineHourlyUnits,
}

/// Hourly marine data returned by Open-Meteo.
///
/// Each field is a parallel array indexed by hour.
#[derive(Debug, Deserialize, Serialize)]
pub struct MarineHourly {
    /// ISO 8601 datetime strings, one per hour.
    pub time: Vec<String>,
    /// Significant wave height (m), one per hour.
    pub wave_height: Vec<f64>,
    /// Mean wave period (s), one per hour.
    pub wave_period: Vec<f64>,
    /// Mean wave direction (°), one per hour.
    pub wave_direction: Vec<f64>,
}

/// A single hour's worth of marine data, produced by [`MarineHourly::hours`].
pub struct HourRecord<'a> {
    pub time: &'a str,
    pub wave_height: f64,
    pub wave_period: f64,
    pub wave_direction: f64,
}

impl MarineHourly {
    /// Iterate over the parallel hour arrays as [`HourRecord`]s.
    ///
    /// Callers no longer need to hand-write the three-level `.zip()` chain.
    ///
    /// # Examples
    ///
    /// ```
    /// # use wx::types::{MarineHourly, MarineHourlyUnits, MarineResponse};
    /// let hourly = MarineHourly {
    ///     time: vec!["2026-04-18T00:00".to_string()],
    ///     wave_height: vec![1.2],
    ///     wave_period: vec![6.5],
    ///     wave_direction: vec![240.0],
    /// };
    /// let hours: Vec<_> = hourly.hours().collect();
    /// assert_eq!(hours[0].time, "2026-04-18T00:00");
    /// assert!((hours[0].wave_height - 1.2).abs() < 0.001);
    /// ```
    pub fn hours(&self) -> impl Iterator<Item = HourRecord<'_>> {
        self.time.iter()
            .zip(self.wave_height.iter())
            .zip(self.wave_period.iter())
            .zip(self.wave_direction.iter())
            .map(|(((time, &wave_height), &wave_period), &wave_direction)| {
                HourRecord {
                    time: time.as_str(),
                    wave_height,
                    wave_period,
                    wave_direction,
                }
            })
    }
}

/// Unit strings for the marine hourly fields.
#[derive(Debug, Deserialize, Serialize)]
pub struct MarineHourlyUnits {
    pub wave_height: String,
    pub wave_period: String,
    pub wave_direction: String,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_name_name_only() {
        let result = GeocodingResult {
            name: "Atlantis".to_string(),
            latitude: 0.0,
            longitude: 0.0,
            country: None,
            admin1: None,
        };
        assert_eq!(result.display_name(), "Atlantis");
    }

    #[test]
    fn test_display_name_with_admin1_only() {
        let result = GeocodingResult {
            name: "Springfield".to_string(),
            latitude: 0.0,
            longitude: 0.0,
            country: None,
            admin1: Some("Illinois".to_string()),
        };
        assert_eq!(result.display_name(), "Springfield, Illinois");
    }

    #[test]
    fn test_display_name_with_country_only() {
        let result = GeocodingResult {
            name: "Monaco".to_string(),
            latitude: 0.0,
            longitude: 0.0,
            country: Some("Monaco".to_string()),
            admin1: None,
        };
        assert_eq!(result.display_name(), "Monaco, Monaco");
    }

    #[test]
    fn test_display_name_with_admin1_and_country() {
        let result = GeocodingResult {
            name: "London".to_string(),
            latitude: 51.5085,
            longitude: -0.1257,
            country: Some("United Kingdom".to_string()),
            admin1: Some("England".to_string()),
        };
        assert_eq!(result.display_name(), "London, England, United Kingdom");
    }

    #[test]
    fn test_clear_sky() {
        assert_eq!(weather_description(0), "Clear sky");
    }

    #[test]
    fn test_mainly_clear() {
        assert_eq!(weather_description(1), "Mainly clear");
    }

    #[test]
    fn test_partly_cloudy() {
        assert_eq!(weather_description(2), "Partly cloudy");
    }

    #[test]
    fn test_overcast() {
        assert_eq!(weather_description(3), "Overcast");
    }

    #[test]
    fn test_fog_codes() {
        assert_eq!(weather_description(45), "Fog");
        assert_eq!(weather_description(48), "Depositing rime fog");
    }

    #[test]
    fn test_drizzle_codes() {
        assert_eq!(weather_description(51), "Light drizzle");
        assert_eq!(weather_description(53), "Moderate drizzle");
        assert_eq!(weather_description(55), "Dense drizzle");
        assert_eq!(weather_description(56), "Light freezing drizzle");
        assert_eq!(weather_description(57), "Dense freezing drizzle");
    }

    #[test]
    fn test_rain_codes() {
        assert_eq!(weather_description(61), "Slight rain");
        assert_eq!(weather_description(63), "Moderate rain");
        assert_eq!(weather_description(65), "Heavy rain");
        assert_eq!(weather_description(66), "Light freezing rain");
        assert_eq!(weather_description(67), "Heavy freezing rain");
    }

    #[test]
    fn test_snow_codes() {
        assert_eq!(weather_description(71), "Slight snow");
        assert_eq!(weather_description(73), "Moderate snow");
        assert_eq!(weather_description(75), "Heavy snow");
        assert_eq!(weather_description(77), "Snow grains");
    }

    #[test]
    fn test_rain_shower_codes() {
        assert_eq!(weather_description(80), "Slight rain showers");
        assert_eq!(weather_description(81), "Moderate rain showers");
        assert_eq!(weather_description(82), "Violent rain showers");
    }

    #[test]
    fn test_snow_shower_codes() {
        assert_eq!(weather_description(85), "Slight snow showers");
        assert_eq!(weather_description(86), "Heavy snow showers");
    }

    #[test]
    fn test_thunderstorm_codes() {
        assert_eq!(weather_description(95), "Thunderstorm");
        assert_eq!(weather_description(96), "Thunderstorm with slight hail");
        assert_eq!(weather_description(99), "Thunderstorm with heavy hail");
    }

    #[test]
    fn test_unknown_code() {
        assert_eq!(weather_description(999), "Unknown");
        assert_eq!(weather_description(-1), "Unknown");
        assert_eq!(weather_description(100), "Unknown");
    }

    // ── DailyWeather::days ────────────────────────────────────────────────────

    fn sample_daily() -> DailyWeather {
        DailyWeather {
            time: vec!["2026-04-18".to_string(), "2026-04-19".to_string()],
            weather_code: vec![2, 61],
            temperature_2m_max: vec![17.4, 14.1],
            temperature_2m_min: vec![9.2, 10.5],
            precipitation_sum: vec![0.0, 4.2],
            wind_speed_10m_max: vec![18.5, 24.3],
        }
    }

    #[test]
    fn test_days_count_matches_time_array() {
        let daily = sample_daily();
        assert_eq!(daily.days().count(), 2);
    }

    #[test]
    fn test_days_first_record_fields() {
        let daily = sample_daily();
        let day = daily.days().next().unwrap();
        assert_eq!(day.date, "2026-04-18");
        assert_eq!(day.weather_code, 2);
        assert!((day.temperature_2m_max - 17.4).abs() < 0.001);
        assert!((day.temperature_2m_min - 9.2).abs() < 0.001);
        assert!((day.precipitation_sum - 0.0).abs() < 0.001);
        assert!((day.wind_speed_10m_max - 18.5).abs() < 0.001);
    }

    #[test]
    fn test_days_second_record_fields() {
        let daily = sample_daily();
        let day = daily.days().nth(1).unwrap();
        assert_eq!(day.date, "2026-04-19");
        assert_eq!(day.weather_code, 61);
        assert!((day.temperature_2m_max - 14.1).abs() < 0.001);
        assert!((day.temperature_2m_min - 10.5).abs() < 0.001);
        assert!((day.precipitation_sum - 4.2).abs() < 0.001);
        assert!((day.wind_speed_10m_max - 24.3).abs() < 0.001);
    }

    #[test]
    fn test_days_empty_returns_no_records() {
        let daily = DailyWeather {
            time: vec![],
            weather_code: vec![],
            temperature_2m_max: vec![],
            temperature_2m_min: vec![],
            precipitation_sum: vec![],
            wind_speed_10m_max: vec![],
        };
        assert_eq!(daily.days().count(), 0);
    }

    // ── MarineHourly::hours ───────────────────────────────────────────────────

    fn sample_hourly() -> MarineHourly {
        MarineHourly {
            time: vec!["2026-04-18T00:00".to_string(), "2026-04-18T01:00".to_string()],
            wave_height: vec![1.2, 1.1],
            wave_period: vec![6.5, 6.3],
            wave_direction: vec![240.0, 238.0],
        }
    }

    #[test]
    fn test_hours_count_matches_time_array() {
        let hourly = sample_hourly();
        assert_eq!(hourly.hours().count(), 2);
    }

    #[test]
    fn test_hours_first_record_fields() {
        let hourly = sample_hourly();
        let hour = hourly.hours().next().unwrap();
        assert_eq!(hour.time, "2026-04-18T00:00");
        assert!((hour.wave_height - 1.2).abs() < 0.001);
        assert!((hour.wave_period - 6.5).abs() < 0.001);
        assert!((hour.wave_direction - 240.0).abs() < 0.001);
    }

    #[test]
    fn test_hours_second_record_fields() {
        let hourly = sample_hourly();
        let hour = hourly.hours().nth(1).unwrap();
        assert_eq!(hour.time, "2026-04-18T01:00");
        assert!((hour.wave_height - 1.1).abs() < 0.001);
        assert!((hour.wave_period - 6.3).abs() < 0.001);
        assert!((hour.wave_direction - 238.0).abs() < 0.001);
    }

    #[test]
    fn test_hours_empty_returns_no_records() {
        let hourly = MarineHourly {
            time: vec![],
            wave_height: vec![],
            wave_period: vec![],
            wave_direction: vec![],
        };
        assert_eq!(hourly.hours().count(), 0);
    }
}

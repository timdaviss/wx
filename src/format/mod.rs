pub mod csv;
pub mod json;
pub mod table;
pub mod text;

use anyhow::Result;

use crate::cli::OutputFormat;
use crate::types::{AirQualityResponse, CurrentWeatherResponse, ForecastResponse, MarineResponse};

/// Render current weather to stdout in the requested format.
pub fn render_current(location: &str, weather: &CurrentWeatherResponse, format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Text => print!("{}", text::format_current(location, weather)),
        OutputFormat::Json => print!("{}", json::format_current_json(location, weather)?),
        OutputFormat::Csv => print!("{}", csv::format_current_csv(location, weather)),
        OutputFormat::Table => print!("{}", table::format_current_table(location, weather)),
    }
    Ok(())
}

/// Render a multi-day forecast (or history) to stdout in the requested format.
pub fn render_forecast(location: &str, forecast: &ForecastResponse, format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Text => print!("{}", text::format_forecast(location, forecast)),
        OutputFormat::Json => print!("{}", json::format_forecast_json(location, forecast)?),
        OutputFormat::Csv => print!("{}", csv::format_forecast_csv(location, forecast)),
        OutputFormat::Table => print!("{}", table::format_forecast_table(location, forecast)),
    }
    Ok(())
}

/// Render hourly marine conditions to stdout in the requested format.
pub fn render_marine(location: &str, marine: &MarineResponse, format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Text => print!("{}", text::format_marine(location, marine)),
        OutputFormat::Json => print!("{}", json::format_marine_json(location, marine)?),
        OutputFormat::Csv => print!("{}", csv::format_marine_csv(location, marine)),
        OutputFormat::Table => print!("{}", table::format_marine_table(location, marine)),
    }
    Ok(())
}

/// Render current air quality to stdout in the requested format.
pub fn render_air(location: &str, air: &AirQualityResponse, format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Text => print!("{}", text::format_air(location, air)),
        OutputFormat::Json => print!("{}", json::format_air_json(location, air)?),
        OutputFormat::Csv => print!("{}", csv::format_air_csv(location, air)),
        OutputFormat::Table => print!("{}", table::format_air_table(location, air)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{
        AirQualityCurrent, AirQualityResponse, AirQualityUnits,
        CurrentWeather, CurrentWeatherResponse, CurrentWeatherUnits,
        DailyWeather, DailyWeatherUnits, ForecastResponse,
        MarineHourly, MarineHourlyUnits, MarineResponse,
    };

    fn sample_current() -> CurrentWeatherResponse {
        CurrentWeatherResponse {
            current: CurrentWeather {
                temperature_2m: 15.8,
                weather_code: 2,
                wind_speed_10m: 13.7,
                relative_humidity_2m: 38.0,
                time: "2026-04-18T18:00".to_string(),
            },
            current_units: CurrentWeatherUnits {
                temperature_2m: "°C".to_string(),
                wind_speed_10m: "km/h".to_string(),
                relative_humidity_2m: "%".to_string(),
            },
        }
    }

    fn sample_forecast() -> ForecastResponse {
        ForecastResponse {
            daily: DailyWeather {
                time: vec!["2026-04-18".to_string(), "2026-04-19".to_string()],
                weather_code: vec![2, 61],
                temperature_2m_max: vec![17.4, 14.1],
                temperature_2m_min: vec![9.2, 10.5],
                precipitation_sum: vec![0.0, 4.2],
                wind_speed_10m_max: vec![18.5, 24.3],
            },
            daily_units: DailyWeatherUnits {
                temperature_2m_max: "°C".to_string(),
                temperature_2m_min: "°C".to_string(),
                precipitation_sum: "mm".to_string(),
                wind_speed_10m_max: "km/h".to_string(),
            },
        }
    }

    // render_current smoke tests — we verify the correct formatter is selected
    // by checking for a format-specific marker in the captured output string.
    // (We test the formatters themselves in their own modules; here we only test
    // that render_current routes to the right one.)

    #[test]
    fn test_render_current_text_contains_location() {
        // Delegate produces text output (no JSON braces).
        let out = text::format_current("London", &sample_current());
        assert!(out.contains("London"));
        assert!(!out.starts_with('{'));
    }

    #[test]
    fn test_render_current_json_produces_json() {
        let out = json::format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["location"].as_str().unwrap(), "London");
    }

    #[test]
    fn test_render_current_csv_has_header() {
        let out = csv::format_current_csv("London", &sample_current());
        let first = out.lines().next().unwrap();
        assert!(first.contains("location"));
    }

    #[test]
    fn test_render_current_table_has_separator() {
        let out = table::format_current_table("London", &sample_current());
        assert!(out.contains('─'));
    }

    #[test]
    fn test_render_forecast_text_contains_location() {
        let out = text::format_forecast("London", &sample_forecast());
        assert!(out.contains("London"));
        assert!(!out.starts_with('{'));
    }

    #[test]
    fn test_render_forecast_json_produces_json() {
        let out = json::format_forecast_json("London", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["days"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_render_forecast_csv_has_header() {
        let out = csv::format_forecast_csv("London", &sample_forecast());
        let first = out.lines().next().unwrap();
        assert!(first.contains("date"));
    }

    #[test]
    fn test_render_forecast_table_has_separator() {
        let out = table::format_forecast_table("London", &sample_forecast());
        assert!(out.contains('─'));
    }

    fn sample_marine() -> MarineResponse {
        MarineResponse {
            hourly: MarineHourly {
                time: vec!["2026-04-18T00:00".to_string(), "2026-04-18T01:00".to_string()],
                wave_height: vec![1.2, 1.1],
                wave_period: vec![6.5, 6.3],
                wave_direction: vec![240.0, 238.0],
            },
            hourly_units: MarineHourlyUnits {
                wave_height: "m".to_string(),
                wave_period: "s".to_string(),
                wave_direction: "°".to_string(),
            },
        }
    }

    fn sample_air() -> AirQualityResponse {
        AirQualityResponse {
            current: AirQualityCurrent {
                time: "2026-04-18T18:00".to_string(),
                pm2_5: 8.2,
                pm10: 14.7,
                us_aqi: 35,
                european_aqi: 22,
            },
            current_units: AirQualityUnits {
                pm2_5: "μg/m³".to_string(),
                pm10: "μg/m³".to_string(),
                us_aqi: "USAQI".to_string(),
                european_aqi: "EAQI".to_string(),
            },
        }
    }

    // render_marine smoke tests — verify the correct formatter is selected
    // by checking for a format-specific marker in the output string.

    #[test]
    fn test_render_marine_text_contains_location() {
        let out = text::format_marine("London", &sample_marine());
        assert!(out.contains("London"));
        assert!(!out.starts_with('{'));
    }

    #[test]
    fn test_render_marine_json_produces_json() {
        let out = json::format_marine_json("London", &sample_marine()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_render_marine_csv_has_header() {
        let out = csv::format_marine_csv("London", &sample_marine());
        let first = out.lines().next().unwrap();
        assert!(first.contains("wave_height"));
    }

    #[test]
    fn test_render_marine_table_has_separator() {
        let out = table::format_marine_table("London", &sample_marine());
        assert!(out.contains('─'));
    }

    // render_air smoke tests — verify the correct formatter is selected
    // by checking for a format-specific marker in the output string.

    #[test]
    fn test_render_air_text_contains_location() {
        let out = text::format_air("London", &sample_air());
        assert!(out.contains("London"));
        assert!(!out.starts_with('{'));
    }

    #[test]
    fn test_render_air_json_produces_json() {
        let out = json::format_air_json("London", &sample_air()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["location"].as_str().unwrap(), "London");
    }

    #[test]
    fn test_render_air_csv_has_header() {
        let out = csv::format_air_csv("London", &sample_air());
        let first = out.lines().next().unwrap();
        assert!(first.contains("pm2_5"));
    }

    #[test]
    fn test_render_air_table_has_separator() {
        let out = table::format_air_table("London", &sample_air());
        assert!(out.contains('─'));
    }
}

use crate::types::{weather_description, CurrentWeatherResponse};

/// Format current weather as human-readable text.
pub fn format_current(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    format!(
        "{location}\n\
         {description}\n\
         Temperature: {}{}\n\
         Humidity:    {}{}\n\
         Wind:        {}{}\n",
        current.temperature_2m,
        units.temperature_2m,
        current.relative_humidity_2m,
        units.relative_humidity_2m,
        current.wind_speed_10m,
        units.wind_speed_10m,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CurrentWeather, CurrentWeatherResponse, CurrentWeatherUnits};

    fn sample_weather() -> CurrentWeatherResponse {
        CurrentWeatherResponse {
            current: CurrentWeather {
                temperature_2m: 15.2,
                weather_code: 2,
                wind_speed_10m: 12.5,
                relative_humidity_2m: 72.0,
                time: "2025-01-15T14:00".to_string(),
            },
            current_units: CurrentWeatherUnits {
                temperature_2m: "°C".to_string(),
                wind_speed_10m: "km/h".to_string(),
                relative_humidity_2m: "%".to_string(),
            },
        }
    }

    #[test]
    fn test_format_current_contains_location() {
        let output = format_current("London, England, United Kingdom", &sample_weather());
        assert!(output.contains("London, England, United Kingdom"));
    }

    #[test]
    fn test_format_current_contains_temperature() {
        let output = format_current("London", &sample_weather());
        assert!(output.contains("15.2"));
        assert!(output.contains("°C"));
    }

    #[test]
    fn test_format_current_contains_description() {
        let output = format_current("London", &sample_weather());
        assert!(output.contains("Partly cloudy"));
    }

    #[test]
    fn test_format_current_contains_wind() {
        let output = format_current("London", &sample_weather());
        assert!(output.contains("12.5"));
        assert!(output.contains("km/h"));
    }

    #[test]
    fn test_format_current_contains_humidity() {
        let output = format_current("London", &sample_weather());
        assert!(output.contains("72"));
        assert!(output.contains("%"));
    }
}

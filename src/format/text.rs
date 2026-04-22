use crate::types::{weather_description, CurrentWeatherResponse, ForecastResponse};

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

/// Format a multi-day forecast as human-readable text.
///
/// Outputs one line per day with date, description, high/low temperatures,
/// precipitation, and maximum wind speed.
pub fn format_forecast(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;
    let days = daily.time.len();

    let mut out = format!("{location}\n");

    for i in 0..days {
        let date = &daily.time[i];
        let description = weather_description(daily.weather_code[i]);
        let t_max = daily.temperature_2m_max[i];
        let t_min = daily.temperature_2m_min[i];
        let precip = daily.precipitation_sum[i];
        let wind = daily.wind_speed_10m_max[i];
        let t_unit = &units.temperature_2m_max;
        let p_unit = &units.precipitation_sum;
        let w_unit = &units.wind_speed_10m_max;

        out.push_str(&format!(
            "{date}  {description:<22}  {t_max}{t_unit} / {t_min}{t_unit}  \
             Precip: {precip}{p_unit}  Wind: {wind}{w_unit}\n"
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{
        CurrentWeather, CurrentWeatherResponse, CurrentWeatherUnits,
        DailyWeather, DailyWeatherUnits, ForecastResponse,
    };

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

    fn sample_forecast() -> ForecastResponse {
        ForecastResponse {
            daily: DailyWeather {
                time: vec![
                    "2026-04-18".to_string(),
                    "2026-04-19".to_string(),
                    "2026-04-20".to_string(),
                ],
                weather_code: vec![2, 61, 3],
                temperature_2m_max: vec![17.4, 14.1, 12.8],
                temperature_2m_min: vec![9.2, 10.5, 8.7],
                precipitation_sum: vec![0.0, 4.2, 1.1],
                wind_speed_10m_max: vec![18.5, 24.3, 15.9],
            },
            daily_units: DailyWeatherUnits {
                temperature_2m_max: "\u{b0}C".to_string(),
                temperature_2m_min: "\u{b0}C".to_string(),
                precipitation_sum: "mm".to_string(),
                wind_speed_10m_max: "km/h".to_string(),
            },
        }
    }

    #[test]
    fn test_format_forecast_contains_location() {
        let output = format_forecast("London, England, United Kingdom", &sample_forecast());
        assert!(output.contains("London, England, United Kingdom"));
    }

    #[test]
    fn test_format_forecast_contains_all_dates() {
        let output = format_forecast("London", &sample_forecast());
        assert!(output.contains("2026-04-18"));
        assert!(output.contains("2026-04-19"));
        assert!(output.contains("2026-04-20"));
    }

    #[test]
    fn test_format_forecast_contains_temperatures() {
        let output = format_forecast("London", &sample_forecast());
        assert!(output.contains("17.4"), "should contain max temp for day 1");
        assert!(output.contains("9.2"), "should contain min temp for day 1");
        assert!(output.contains("\u{b0}C"));
    }

    #[test]
    fn test_format_forecast_contains_descriptions() {
        let output = format_forecast("London", &sample_forecast());
        assert!(output.contains("Partly cloudy"));
        assert!(output.contains("Slight rain"));
        assert!(output.contains("Overcast"));
    }

    #[test]
    fn test_format_forecast_contains_precipitation() {
        let output = format_forecast("London", &sample_forecast());
        assert!(output.contains("4.2"), "should contain precip for day 2");
        assert!(output.contains("mm"));
    }

    #[test]
    fn test_format_forecast_contains_wind() {
        let output = format_forecast("London", &sample_forecast());
        assert!(output.contains("24.3"), "should contain max wind for day 2");
        assert!(output.contains("km/h"));
    }

    #[test]
    fn test_format_forecast_line_count() {
        // Header line + one line per day
        let output = format_forecast("London", &sample_forecast());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 4, "expected 1 header + 3 day lines");
    }
}

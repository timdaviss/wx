use crate::types::{weather_description, CurrentWeatherResponse, ForecastResponse};

/// Format current weather as a JSON string.
///
/// Outputs a JSON object with a `location` field plus the current
/// temperature, humidity, wind speed, weather code, and description.
///
/// ```
/// # use wx::format::json::format_current_json;
/// # use wx::types::{CurrentWeather, CurrentWeatherResponse, CurrentWeatherUnits};
/// let weather = CurrentWeatherResponse {
///     current: CurrentWeather {
///         temperature_2m: 15.8,
///         weather_code: 2,
///         wind_speed_10m: 13.7,
///         relative_humidity_2m: 38.0,
///         time: "2026-04-18T18:00".to_string(),
///     },
///     current_units: CurrentWeatherUnits {
///         temperature_2m: "°C".to_string(),
///         wind_speed_10m: "km/h".to_string(),
///         relative_humidity_2m: "%".to_string(),
///     },
/// };
/// let json = format_current_json("London, England, United Kingdom", &weather);
/// assert!(json.contains("\"location\""));
/// assert!(json.contains("15.8"));
/// ```
pub fn format_current_json(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    format!(
        "{{\n  \
         \"location\": \"{location}\",\n  \
         \"time\": \"{time}\",\n  \
         \"weather_code\": {code},\n  \
         \"description\": \"{description}\",\n  \
         \"temperature\": {temp},\n  \
         \"temperature_unit\": \"{t_unit}\",\n  \
         \"humidity\": {hum},\n  \
         \"humidity_unit\": \"{h_unit}\",\n  \
         \"wind_speed\": {wind},\n  \
         \"wind_speed_unit\": \"{w_unit}\"\n\
         }}",
        location = escape_json(location),
        time = current.time,
        code = current.weather_code,
        description = description,
        temp = current.temperature_2m,
        t_unit = units.temperature_2m,
        hum = current.relative_humidity_2m,
        h_unit = units.relative_humidity_2m,
        wind = current.wind_speed_10m,
        w_unit = units.wind_speed_10m,
    )
}

/// Format a multi-day forecast as a JSON string.
///
/// Outputs a JSON object with a `location` field and a `days` array.
/// Each element in `days` contains the date, weather code, description,
/// high/low temperatures, precipitation, and maximum wind speed.
pub fn format_forecast_json(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;
    let days_count = daily.time.len();

    let mut out = format!(
        "{{\n  \"location\": \"{loc}\",\n  \"days\": [\n",
        loc = escape_json(location)
    );

    for i in 0..days_count {
        let description = weather_description(daily.weather_code[i]);
        let comma = if i + 1 < days_count { "," } else { "" };
        out.push_str(&format!(
            "    {{\n      \
             \"date\": \"{date}\",\n      \
             \"weather_code\": {code},\n      \
             \"description\": \"{description}\",\n      \
             \"temperature_max\": {t_max},\n      \
             \"temperature_min\": {t_min},\n      \
             \"temperature_unit\": \"{t_unit}\",\n      \
             \"precipitation\": {precip},\n      \
             \"precipitation_unit\": \"{p_unit}\",\n      \
             \"wind_speed_max\": {wind},\n      \
             \"wind_speed_unit\": \"{w_unit}\"\n    \
             }}{comma}\n",
            date = daily.time[i],
            code = daily.weather_code[i],
            description = description,
            t_max = daily.temperature_2m_max[i],
            t_min = daily.temperature_2m_min[i],
            t_unit = units.temperature_2m_max,
            precip = daily.precipitation_sum[i],
            p_unit = units.precipitation_sum,
            wind = daily.wind_speed_10m_max[i],
            w_unit = units.wind_speed_10m_max,
            comma = comma,
        ));
    }

    out.push_str("  ]\n}");
    out
}

/// Escape a string for safe embedding in a JSON value.
///
/// Handles backslashes, double quotes, and common control characters.
fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{
        CurrentWeather, CurrentWeatherResponse, CurrentWeatherUnits, DailyWeather,
        DailyWeatherUnits, ForecastResponse,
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
                temperature_2m_max: "°C".to_string(),
                temperature_2m_min: "°C".to_string(),
                precipitation_sum: "mm".to_string(),
                wind_speed_10m_max: "km/h".to_string(),
            },
        }
    }

    // ── format_current_json ───────────────────────────────────────────────────

    #[test]
    fn test_current_json_is_valid_json() {
        let output = format_current_json("London, England, United Kingdom", &sample_current());
        // Verify it can be parsed back by serde_json.
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_current_json_contains_location() {
        let output =
            format_current_json("London, England, United Kingdom", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_current_json_contains_temperature() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001);
        assert_eq!(parsed["temperature_unit"].as_str().unwrap(), "°C");
    }

    #[test]
    fn test_current_json_contains_humidity() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["humidity"].as_f64().unwrap() - 38.0).abs() < 0.001);
        assert_eq!(parsed["humidity_unit"].as_str().unwrap(), "%");
    }

    #[test]
    fn test_current_json_contains_wind() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["wind_speed"].as_f64().unwrap() - 13.7).abs() < 0.001);
        assert_eq!(parsed["wind_speed_unit"].as_str().unwrap(), "km/h");
    }

    #[test]
    fn test_current_json_contains_description() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["description"].as_str().unwrap(), "Partly cloudy");
    }

    #[test]
    fn test_current_json_contains_weather_code() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["weather_code"].as_i64().unwrap(), 2);
    }

    #[test]
    fn test_current_json_contains_time() {
        let output = format_current_json("London", &sample_current());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["time"].as_str().unwrap(), "2026-04-18T18:00");
    }

    // ── format_forecast_json ──────────────────────────────────────────────────

    #[test]
    fn test_forecast_json_is_valid_json() {
        let output = format_forecast_json("London, England, United Kingdom", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_forecast_json_contains_location() {
        let output =
            format_forecast_json("London, England, United Kingdom", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_forecast_json_days_count() {
        let output = format_forecast_json("London", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_forecast_json_day_fields() {
        let output = format_forecast_json("London", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        let day0 = &parsed["days"][0];
        assert_eq!(day0["date"].as_str().unwrap(), "2026-04-18");
        assert_eq!(day0["weather_code"].as_i64().unwrap(), 2);
        assert_eq!(day0["description"].as_str().unwrap(), "Partly cloudy");
        assert!((day0["temperature_max"].as_f64().unwrap() - 17.4).abs() < 0.001);
        assert!((day0["temperature_min"].as_f64().unwrap() - 9.2).abs() < 0.001);
        assert_eq!(day0["temperature_unit"].as_str().unwrap(), "°C");
        assert!((day0["precipitation"].as_f64().unwrap() - 0.0).abs() < 0.001);
        assert_eq!(day0["precipitation_unit"].as_str().unwrap(), "mm");
        assert!((day0["wind_speed_max"].as_f64().unwrap() - 18.5).abs() < 0.001);
        assert_eq!(day0["wind_speed_unit"].as_str().unwrap(), "km/h");
    }

    #[test]
    fn test_forecast_json_all_dates_present() {
        let output = format_forecast_json("London", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        let days = parsed["days"].as_array().unwrap();
        assert_eq!(days[0]["date"].as_str().unwrap(), "2026-04-18");
        assert_eq!(days[1]["date"].as_str().unwrap(), "2026-04-19");
        assert_eq!(days[2]["date"].as_str().unwrap(), "2026-04-20");
    }

    #[test]
    fn test_forecast_json_day2_description() {
        let output = format_forecast_json("London", &sample_forecast());
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["days"][1]["description"].as_str().unwrap(),
            "Slight rain"
        );
    }

    // ── escape_json ───────────────────────────────────────────────────────────

    #[test]
    fn test_escape_json_plain() {
        assert_eq!(escape_json("London"), "London");
    }

    #[test]
    fn test_escape_json_double_quote() {
        assert_eq!(escape_json(r#"say "hello""#), r#"say \"hello\""#);
    }

    #[test]
    fn test_escape_json_backslash() {
        assert_eq!(escape_json(r"C:\path"), r"C:\\path");
    }

    #[test]
    fn test_escape_json_newline() {
        assert_eq!(escape_json("line1\nline2"), "line1\\nline2");
    }

    // ── integration with MockHttpClient ───────────────────────────────────────

    #[test]
    fn test_format_current_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/now_london.json")
            .expect("fixture now_london.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_json("London, England, United Kingdom", &weather);
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
        assert!((parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001);
    }

    #[test]
    fn test_format_forecast_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_json("London, England, United Kingdom", &forecast);
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!((parsed["days"][0]["temperature_max"].as_f64().unwrap() - 17.4).abs() < 0.001);
    }
}

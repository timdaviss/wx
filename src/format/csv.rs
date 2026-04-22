use crate::types::{weather_description, CurrentWeatherResponse, ForecastResponse};

/// Format current weather as a CSV string.
///
/// Outputs a header row followed by a single data row with the location,
/// time, weather code, description, temperature, humidity, and wind speed.
/// Fields that contain commas are quoted per RFC 4180.
pub fn format_current_csv(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    let mut out = String::new();
    // Header row
    out.push_str("location,time,weather_code,description,");
    out.push_str("temperature,temperature_unit,humidity,humidity_unit,");
    out.push_str("wind_speed,wind_speed_unit\n");
    // Data row
    out.push_str(&format!(
        "{loc},{time},{code},{desc},{temp},{t_unit},{hum},{h_unit},{wind},{w_unit}\n",
        loc = escape_csv(location),
        time = current.time,
        code = current.weather_code,
        desc = escape_csv(description),
        temp = current.temperature_2m,
        t_unit = escape_csv(&units.temperature_2m),
        hum = current.relative_humidity_2m,
        h_unit = escape_csv(&units.relative_humidity_2m),
        wind = current.wind_speed_10m,
        w_unit = escape_csv(&units.wind_speed_10m),
    ));
    out
}

/// Format a multi-day forecast as a CSV string.
///
/// Outputs a header row followed by one data row per forecast day with
/// the location, date, weather code, description, max/min temperatures,
/// precipitation, and maximum wind speed.
pub fn format_forecast_csv(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;
    let days = daily.time.len();

    let mut out = String::new();
    // Header row
    out.push_str("location,date,weather_code,description,");
    out.push_str("temperature_max,temperature_min,temperature_unit,");
    out.push_str("precipitation,precipitation_unit,wind_speed_max,wind_speed_unit\n");

    let loc = escape_csv(location);
    let t_unit = escape_csv(&units.temperature_2m_max);
    let p_unit = escape_csv(&units.precipitation_sum);
    let w_unit = escape_csv(&units.wind_speed_10m_max);

    for i in 0..days {
        let description = weather_description(daily.weather_code[i]);
        out.push_str(&format!(
            "{loc},{date},{code},{desc},{t_max},{t_min},{t_unit},{precip},{p_unit},{wind},{w_unit}\n",
            loc = loc,
            date = daily.time[i],
            code = daily.weather_code[i],
            desc = escape_csv(description),
            t_max = daily.temperature_2m_max[i],
            t_min = daily.temperature_2m_min[i],
            t_unit = t_unit,
            precip = daily.precipitation_sum[i],
            p_unit = p_unit,
            wind = daily.wind_speed_10m_max[i],
            w_unit = w_unit,
        ));
    }

    out
}

/// Escape a field for safe embedding in a CSV value.
///
/// If the value contains a comma, double-quote, or newline it is wrapped in
/// double-quotes and any embedded double-quotes are doubled per RFC 4180.
fn escape_csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        let escaped = s.replace('"', "\"\"");
        format!("\"{escaped}\"")
    } else {
        s.to_string()
    }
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

    // ── format_current_csv ────────────────────────────────────────────────────

    #[test]
    fn test_current_csv_has_header_row() {
        let output = format_current_csv("London", &sample_current());
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "header should contain 'location'");
        assert!(first_line.contains("temperature"), "header should contain 'temperature'");
        assert!(first_line.contains("wind_speed"), "header should contain 'wind_speed'");
    }

    #[test]
    fn test_current_csv_has_data_row() {
        let output = format_current_csv("London", &sample_current());
        let lines: Vec<&str> = output.lines().collect();
        // header + 1 data row
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
    }

    #[test]
    fn test_current_csv_contains_location() {
        let output = format_current_csv("London, England, United Kingdom", &sample_current());
        // Location with commas gets quoted per RFC 4180.
        assert!(
            output.contains("\"London, England, United Kingdom\""),
            "location with commas should be quoted in CSV"
        );
    }

    #[test]
    fn test_current_csv_contains_temperature() {
        let output = format_current_csv("London", &sample_current());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("15.8"), "data row should contain temperature");
    }

    #[test]
    fn test_current_csv_contains_humidity() {
        let output = format_current_csv("London", &sample_current());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("38"), "data row should contain humidity");
    }

    #[test]
    fn test_current_csv_contains_wind_speed() {
        let output = format_current_csv("London", &sample_current());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("13.7"), "data row should contain wind speed");
    }

    #[test]
    fn test_current_csv_contains_description() {
        let output = format_current_csv("London", &sample_current());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("Partly cloudy"), "data row should contain weather description");
    }

    #[test]
    fn test_current_csv_contains_time() {
        let output = format_current_csv("London", &sample_current());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("2026-04-18T18:00"), "data row should contain time");
    }

    #[test]
    fn test_current_csv_field_count() {
        let output = format_current_csv("London", &sample_current());
        let header = output.lines().next().unwrap();
        let data = output.lines().nth(1).unwrap();
        let header_count = header.split(',').count();
        let data_count = data.split(',').count();
        assert_eq!(
            header_count, data_count,
            "header and data rows should have the same number of fields"
        );
    }

    // ── format_forecast_csv ───────────────────────────────────────────────────

    #[test]
    fn test_forecast_csv_has_header_row() {
        let output = format_forecast_csv("London", &sample_forecast());
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "header should contain 'location'");
        assert!(first_line.contains("date"), "header should contain 'date'");
        assert!(first_line.contains("temperature_max"), "header should contain 'temperature_max'");
        assert!(first_line.contains("precipitation"), "header should contain 'precipitation'");
    }

    #[test]
    fn test_forecast_csv_has_correct_row_count() {
        let output = format_forecast_csv("London", &sample_forecast());
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
    }

    #[test]
    fn test_forecast_csv_contains_all_dates() {
        let output = format_forecast_csv("London", &sample_forecast());
        assert!(output.contains("2026-04-18"), "should contain first date");
        assert!(output.contains("2026-04-19"), "should contain second date");
        assert!(output.contains("2026-04-20"), "should contain third date");
    }

    #[test]
    fn test_forecast_csv_contains_temperatures() {
        let output = format_forecast_csv("London", &sample_forecast());
        assert!(output.contains("17.4"), "should contain max temp for day 1");
        assert!(output.contains("9.2"), "should contain min temp for day 1");
    }

    #[test]
    fn test_forecast_csv_contains_precipitation() {
        let output = format_forecast_csv("London", &sample_forecast());
        assert!(output.contains("4.2"), "should contain precipitation for day 2");
    }

    #[test]
    fn test_forecast_csv_contains_wind() {
        let output = format_forecast_csv("London", &sample_forecast());
        assert!(output.contains("24.3"), "should contain max wind for day 2");
    }

    #[test]
    fn test_forecast_csv_contains_descriptions() {
        let output = format_forecast_csv("London", &sample_forecast());
        assert!(output.contains("Partly cloudy"), "should contain day 1 description");
        assert!(output.contains("Slight rain"), "should contain day 2 description");
        assert!(output.contains("Overcast"), "should contain day 3 description");
    }

    #[test]
    fn test_forecast_csv_location_with_commas() {
        let output =
            format_forecast_csv("London, England, United Kingdom", &sample_forecast());
        assert!(
            output.contains("\"London, England, United Kingdom\""),
            "location with commas should be quoted in CSV"
        );
    }

    #[test]
    fn test_forecast_csv_field_count_consistent() {
        let output = format_forecast_csv("London", &sample_forecast());
        let mut lines = output.lines();
        let header_count = lines.next().unwrap().split(',').count();
        for line in lines {
            assert_eq!(
                line.split(',').count(),
                header_count,
                "all rows should have the same field count"
            );
        }
    }

    // ── escape_csv ────────────────────────────────────────────────────────────

    #[test]
    fn test_escape_csv_plain() {
        assert_eq!(escape_csv("London"), "London");
    }

    #[test]
    fn test_escape_csv_with_comma() {
        assert_eq!(escape_csv("London, England"), "\"London, England\"");
    }

    #[test]
    fn test_escape_csv_with_double_quote() {
        // RFC 4180: embedded double-quotes are doubled and the whole field is quoted.
        // say "hello" → "say ""hello"""
        let input = r#"say "hello""#;
        let output = escape_csv(input);
        assert!(output.starts_with('"'), "should start with quote");
        assert!(output.ends_with('"'), "should end with quote");
        assert!(output.contains("\"\"hello\"\""), "inner quotes should be doubled");
    }

    #[test]
    fn test_escape_csv_with_newline() {
        assert_eq!(escape_csv("line1\nline2"), "\"line1\nline2\"");
    }

    #[test]
    fn test_escape_csv_empty() {
        assert_eq!(escape_csv(""), "");
    }

    // ── integration with fixtures ─────────────────────────────────────────────

    #[test]
    fn test_format_current_csv_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/now_london.json")
            .expect("fixture now_london.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_csv("London, England, United Kingdom", &weather);
        let lines: Vec<&str> = output.lines().collect();
        // header + 1 data row
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(output.contains("15.8"), "should contain temperature from fixture");
        assert!(output.contains("13.7"), "should contain wind speed from fixture");
    }

    #[test]
    fn test_format_forecast_csv_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_csv("London, England, United Kingdom", &forecast);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        assert!(output.contains("17.4"), "should contain max temp from fixture");
        assert!(output.contains("2026-04-18"), "should contain date from fixture");
    }
}

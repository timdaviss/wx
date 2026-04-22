use serde_json::json;

use crate::types::{us_aqi_category, weather_description, AirQualityResponse, CurrentWeatherResponse, ForecastResponse, MarineResponse};

/// Serialize a `serde_json::Value` to a pretty-printed JSON string with a
/// trailing newline.
///
/// Extracted to eliminate the identical three-line pattern that would
/// otherwise appear in every public formatter function.
fn to_json_string(value: serde_json::Value) -> serde_json::Result<String> {
    let mut s = serde_json::to_string_pretty(&value)?;
    s.push('\n');
    Ok(s)
}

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
/// let json = format_current_json("London, England, United Kingdom", &weather).unwrap();
/// assert!(json.contains("\"location\""));
/// assert!(json.contains("15.8"));
/// ```
pub fn format_current_json(location: &str, weather: &CurrentWeatherResponse) -> serde_json::Result<String> {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    let value = json!({
        "location": location,
        "time": current.time,
        "weather_code": current.weather_code,
        "description": description,
        "temperature": current.temperature_2m,
        "temperature_unit": units.temperature_2m,
        "humidity": current.relative_humidity_2m,
        "humidity_unit": units.relative_humidity_2m,
        "wind_speed": current.wind_speed_10m,
        "wind_speed_unit": units.wind_speed_10m,
    });

    to_json_string(value)
}

/// Format a multi-day forecast as a JSON string.
///
/// Outputs a JSON object with a `location` field and a `days` array.
/// Each element in `days` contains the date, weather code, description,
/// high/low temperatures, precipitation, and maximum wind speed.
pub fn format_forecast_json(location: &str, forecast: &ForecastResponse) -> serde_json::Result<String> {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;

    let days: Vec<serde_json::Value> = daily.days()
        .map(|day| {
            let description = weather_description(day.weather_code);
            json!({
                "date": day.date,
                "weather_code": day.weather_code,
                "description": description,
                "temperature_max": day.temperature_2m_max,
                "temperature_min": day.temperature_2m_min,
                "temperature_unit": units.temperature_2m_max,
                "precipitation": day.precipitation_sum,
                "precipitation_unit": units.precipitation_sum,
                "wind_speed_max": day.wind_speed_10m_max,
                "wind_speed_unit": units.wind_speed_10m_max,
            })
        })
        .collect();

    let value = json!({
        "location": location,
        "days": days,
    });

    to_json_string(value)
}

/// Format hourly marine conditions as a JSON string.
///
/// Outputs a JSON object with a `location` field and an `hours` array.
/// Each element in `hours` contains the timestamp, wave height, wave
/// period, and wave direction together with their unit strings.
pub fn format_marine_json(location: &str, marine: &MarineResponse) -> serde_json::Result<String> {
    let hourly = &marine.hourly;
    let units = &marine.hourly_units;

    let hours: Vec<serde_json::Value> = hourly.hours()
        .map(|hour| {
            json!({
                "time": hour.time,
                "wave_height": hour.wave_height,
                "wave_height_unit": units.wave_height,
                "wave_period": hour.wave_period,
                "wave_period_unit": units.wave_period,
                "wave_direction": hour.wave_direction,
                "wave_direction_unit": units.wave_direction,
            })
        })
        .collect();

    let value = json!({
        "location": location,
        "hours": hours,
    });

    to_json_string(value)
}

/// Format current air quality as a JSON string.
///
/// Outputs a JSON object with a `location` field plus PM2.5, PM10,
/// US AQI with its category string, and European AQI.
pub fn format_air_json(location: &str, air: &AirQualityResponse) -> serde_json::Result<String> {
    let current = &air.current;
    let units = &air.current_units;
    let category = us_aqi_category(current.us_aqi);

    let value = json!({
        "location": location,
        "time": current.time,
        "pm2_5": current.pm2_5,
        "pm2_5_unit": units.pm2_5,
        "pm10": current.pm10,
        "pm10_unit": units.pm10,
        "us_aqi": current.us_aqi,
        "us_aqi_category": category,
        "european_aqi": current.european_aqi,
    });

    to_json_string(value)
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
        let output = format_current_json("London, England, United Kingdom", &sample_current()).unwrap();
        // Verify it can be parsed back by serde_json.
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_current_json_contains_location() {
        let output =
            format_current_json("London, England, United Kingdom", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_current_json_contains_temperature() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001);
        assert_eq!(parsed["temperature_unit"].as_str().unwrap(), "°C");
    }

    #[test]
    fn test_current_json_contains_humidity() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["humidity"].as_f64().unwrap() - 38.0).abs() < 0.001);
        assert_eq!(parsed["humidity_unit"].as_str().unwrap(), "%");
    }

    #[test]
    fn test_current_json_contains_wind() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["wind_speed"].as_f64().unwrap() - 13.7).abs() < 0.001);
        assert_eq!(parsed["wind_speed_unit"].as_str().unwrap(), "km/h");
    }

    #[test]
    fn test_current_json_contains_description() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["description"].as_str().unwrap(), "Partly cloudy");
    }

    #[test]
    fn test_current_json_contains_weather_code() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["weather_code"].as_i64().unwrap(), 2);
    }

    #[test]
    fn test_current_json_contains_time() {
        let output = format_current_json("London", &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["time"].as_str().unwrap(), "2026-04-18T18:00");
    }

    #[test]
    fn test_current_json_location_with_special_chars() {
        // serde_json handles escaping automatically — verify round-trip correctness.
        let location = r#"Say "Hello" & Goodbye"#;
        let output = format_current_json(location, &sample_current()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["location"].as_str().unwrap(), location);
    }

    // ── format_forecast_json ──────────────────────────────────────────────────

    #[test]
    fn test_forecast_json_is_valid_json() {
        let output = format_forecast_json("London, England, United Kingdom", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_forecast_json_contains_location() {
        let output =
            format_forecast_json("London, England, United Kingdom", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_forecast_json_days_count() {
        let output = format_forecast_json("London", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn test_forecast_json_day_fields() {
        let output = format_forecast_json("London", &sample_forecast()).unwrap();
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
        let output = format_forecast_json("London", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        let days = parsed["days"].as_array().unwrap();
        assert_eq!(days[0]["date"].as_str().unwrap(), "2026-04-18");
        assert_eq!(days[1]["date"].as_str().unwrap(), "2026-04-19");
        assert_eq!(days[2]["date"].as_str().unwrap(), "2026-04-20");
    }

    #[test]
    fn test_forecast_json_day2_description() {
        let output = format_forecast_json("London", &sample_forecast()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["days"][1]["description"].as_str().unwrap(),
            "Slight rain"
        );
    }

    // ── integration with fixtures ─────────────────────────────────────────────

    #[test]
    fn test_format_current_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/now_london.json")
            .expect("fixture now_london.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_json("London, England, United Kingdom", &weather).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
        assert!((parsed["temperature"].as_f64().unwrap() - 15.8).abs() < 0.001);
    }

    #[test]
    fn test_format_current_json_imperial_from_fixture() {
        // Verify that format_current_json produces the correct imperial unit
        // strings (°F, mp/h) and values when built from the imperial fixture —
        // closing the gap where format_current_json in the JSON formatter was
        // only tested against the metric fixture and had no corresponding
        // fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/now_london_imperial.json")
            .expect("fixture now_london_imperial.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_json("London, England, United Kingdom", &weather).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom",
            "location should match"
        );
        assert!(
            (parsed["temperature"].as_f64().unwrap() - 60.4).abs() < 0.001,
            "unexpected temperature in imperial JSON output: {}",
            parsed["temperature"]
        );
        assert_eq!(
            parsed["temperature_unit"].as_str().unwrap(),
            "\u{b0}F",
            "temperature unit should be °F in imperial mode"
        );
        assert!(
            (parsed["wind_speed"].as_f64().unwrap() - 8.5).abs() < 0.001,
            "unexpected wind speed in imperial JSON output: {}",
            parsed["wind_speed"]
        );
        assert_eq!(
            parsed["wind_speed_unit"].as_str().unwrap(),
            "mp/h",
            "wind speed unit should be mp/h in imperial mode"
        );
        assert_eq!(
            parsed["description"].as_str().unwrap(),
            "Partly cloudy",
            "description for weather code 2 should be Partly cloudy"
        );
        assert_eq!(
            parsed["time"].as_str().unwrap(),
            "2026-04-18T18:00",
            "time should match the imperial fixture"
        );
    }

    #[test]
    fn test_format_forecast_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_json("London, England, United Kingdom", &forecast).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["days"].as_array().unwrap().len(), 3);
        assert!((parsed["days"][0]["temperature_max"].as_f64().unwrap() - 17.4).abs() < 0.001);
    }

    #[test]
    fn test_format_forecast_json_imperial_from_fixture() {
        // Verify that format_forecast_json produces the correct imperial unit
        // strings (°F, mp/h, inch) and values when built from the imperial
        // forecast fixture — closing the gap where format_forecast_json in the
        // JSON formatter was tested against the metric fixture but had no
        // corresponding fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
            .expect("fixture forecast_london_imperial.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output =
            format_forecast_json("London, England, United Kingdom", &forecast).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom",
            "location field should match"
        );
        assert_eq!(
            parsed["days"].as_array().unwrap().len(),
            3,
            "should have 3 forecast days from the imperial fixture"
        );
        // temperature_unit must be °F
        assert_eq!(
            parsed["days"][0]["temperature_unit"].as_str().unwrap(),
            "\u{b0}F",
            "temperature_unit should be °F in imperial mode"
        );
        // Day 0: max 63.3 °F, min 48.6 °F
        assert!(
            (parsed["days"][0]["temperature_max"].as_f64().unwrap() - 63.3).abs() < 0.001,
            "unexpected day 0 temperature_max in imperial JSON: {}",
            parsed["days"][0]["temperature_max"]
        );
        assert!(
            (parsed["days"][0]["temperature_min"].as_f64().unwrap() - 48.6).abs() < 0.001,
            "unexpected day 0 temperature_min in imperial JSON: {}",
            parsed["days"][0]["temperature_min"]
        );
        // Day 1: max 57.4 °F; precipitation 0.17 inch; wind 15.1 mp/h
        assert!(
            (parsed["days"][1]["temperature_max"].as_f64().unwrap() - 57.4).abs() < 0.001,
            "unexpected day 1 temperature_max in imperial JSON: {}",
            parsed["days"][1]["temperature_max"]
        );
        assert!(
            (parsed["days"][1]["precipitation"].as_f64().unwrap() - 0.17).abs() < 0.001,
            "unexpected day 1 precipitation in imperial JSON: {}",
            parsed["days"][1]["precipitation"]
        );
        assert_eq!(
            parsed["days"][1]["precipitation_unit"].as_str().unwrap(),
            "inch",
            "precipitation_unit should be inch in imperial mode"
        );
        assert!(
            (parsed["days"][1]["wind_speed_max"].as_f64().unwrap() - 15.1).abs() < 0.001,
            "unexpected day 1 wind_speed_max in imperial JSON: {}",
            parsed["days"][1]["wind_speed_max"]
        );
        assert_eq!(
            parsed["days"][1]["wind_speed_unit"].as_str().unwrap(),
            "mp/h",
            "wind_speed_unit should be mp/h in imperial mode"
        );
        // All three dates must be present
        assert_eq!(parsed["days"][0]["date"].as_str().unwrap(), "2026-04-18");
        assert_eq!(parsed["days"][1]["date"].as_str().unwrap(), "2026-04-19");
        assert_eq!(parsed["days"][2]["date"].as_str().unwrap(), "2026-04-20");
        // Descriptions from weather codes 2, 61, 3
        assert_eq!(
            parsed["days"][0]["description"].as_str().unwrap(),
            "Partly cloudy",
            "day 0 description should be Partly cloudy for code 2"
        );
        assert_eq!(
            parsed["days"][1]["description"].as_str().unwrap(),
            "Slight rain",
            "day 1 description should be Slight rain for code 61"
        );
        assert_eq!(
            parsed["days"][2]["description"].as_str().unwrap(),
            "Overcast",
            "day 2 description should be Overcast for code 3"
        );
    }

    // ── format_marine_json ───────────────────────────────────────────────────

    fn sample_marine() -> MarineResponse {
        use crate::types::{MarineHourly, MarineHourlyUnits};
        MarineResponse {
            hourly: MarineHourly {
                time: vec![
                    "2026-04-18T00:00".to_string(),
                    "2026-04-18T01:00".to_string(),
                ],
                wave_height: vec![1.2, 1.1],
                wave_period: vec![6.5, 6.3],
                wave_direction: vec![240.0, 238.0],
            },
            hourly_units: MarineHourlyUnits {
                wave_height: "m".to_string(),
                wave_period: "s".to_string(),
                wave_direction: "\u{b0}".to_string(),
            },
        }
    }

    #[test]
    fn test_marine_json_is_valid_json() {
        let output = format_marine_json("London", &sample_marine()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_marine_json_contains_location() {
        let output = format_marine_json("London, England, United Kingdom", &sample_marine()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_marine_json_hours_count() {
        let output = format_marine_json("London", &sample_marine()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_marine_json_hour_fields() {
        let output = format_marine_json("London", &sample_marine()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        let h0 = &parsed["hours"][0];
        assert_eq!(h0["time"].as_str().unwrap(), "2026-04-18T00:00");
        assert!((h0["wave_height"].as_f64().unwrap() - 1.2).abs() < 0.001);
        assert_eq!(h0["wave_height_unit"].as_str().unwrap(), "m");
        assert!((h0["wave_period"].as_f64().unwrap() - 6.5).abs() < 0.001);
        assert_eq!(h0["wave_period_unit"].as_str().unwrap(), "s");
        assert!((h0["wave_direction"].as_f64().unwrap() - 240.0).abs() < 0.001);
    }

    #[test]
    fn test_marine_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine_json("London, England, United Kingdom", &marine).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["hours"].as_array().unwrap().len(), 3);
        assert!((parsed["hours"][0]["wave_height"].as_f64().unwrap() - 1.2).abs() < 0.001);
    }

    #[test]
    fn test_format_marine_json_imperial_from_fixture() {
        // Verify that format_marine_json produces the correct imperial unit string
        // (ft) and values when built from the imperial marine fixture — closing
        // the gap where format_marine_json was only tested against the metric
        // fixture and had no corresponding fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
            .expect("fixture marine_london_imperial.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine_json("London, England, United Kingdom", &marine).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        // Three hourly rows from the imperial fixture
        assert_eq!(
            parsed["hours"].as_array().unwrap().len(),
            3,
            "should have 3 hours from the imperial fixture"
        );

        // Wave height unit must be ft, not m
        assert_eq!(
            parsed["hours"][0]["wave_height_unit"].as_str().unwrap(),
            "ft",
            "wave_height_unit should be ft in imperial mode"
        );

        // First hour wave height: 3.9 ft
        assert!(
            (parsed["hours"][0]["wave_height"].as_f64().unwrap() - 3.9).abs() < 0.001,
            "unexpected first wave height in imperial JSON output: {}",
            parsed["hours"][0]["wave_height"]
        );

        // Second hour wave height: 3.6 ft
        assert!(
            (parsed["hours"][1]["wave_height"].as_f64().unwrap() - 3.6).abs() < 0.001,
            "unexpected second wave height in imperial JSON output: {}",
            parsed["hours"][1]["wave_height"]
        );

        // Third hour wave height: 3.3 ft
        assert!(
            (parsed["hours"][2]["wave_height"].as_f64().unwrap() - 3.3).abs() < 0.001,
            "unexpected third wave height in imperial JSON output: {}",
            parsed["hours"][2]["wave_height"]
        );

        // Wave period unit is unchanged (s) between unit systems
        assert_eq!(
            parsed["hours"][0]["wave_period_unit"].as_str().unwrap(),
            "s",
            "wave_period_unit should be s"
        );

        // First timestamp from the fixture
        assert_eq!(
            parsed["hours"][0]["time"].as_str().unwrap(),
            "2026-04-18T00:00",
            "first timestamp should match the imperial fixture"
        );

        // location field must be present
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom",
            "location field should match"
        );
    }

    // ── format_air_json ────────────────────────────────────────────────────

    fn sample_air() -> crate::types::AirQualityResponse {
        use crate::types::{AirQualityCurrent, AirQualityResponse, AirQualityUnits};
        AirQualityResponse {
            current: AirQualityCurrent {
                time: "2026-04-18T18:00".to_string(),
                pm2_5: 8.2,
                pm10: 14.7,
                us_aqi: 35,
                european_aqi: 22,
            },
            current_units: AirQualityUnits {
                pm2_5: "\u{03bc}g/m\u{00b3}".to_string(),
                pm10: "\u{03bc}g/m\u{00b3}".to_string(),
                us_aqi: "USAQI".to_string(),
                european_aqi: "EAQI".to_string(),
            },
        }
    }

    #[test]
    fn test_air_json_is_valid_json() {
        let output = format_air_json("London", &sample_air()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("output is not valid JSON: {e}\n---\n{output}"));
        assert!(parsed.is_object());
    }

    #[test]
    fn test_air_json_contains_location() {
        let output = format_air_json("London, England, United Kingdom", &sample_air()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            "London, England, United Kingdom"
        );
    }

    #[test]
    fn test_air_json_contains_pm_values() {
        let output = format_air_json("London", &sample_air()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert!((parsed["pm2_5"].as_f64().unwrap() - 8.2).abs() < 0.001);
        assert!((parsed["pm10"].as_f64().unwrap() - 14.7).abs() < 0.001);
    }

    #[test]
    fn test_air_json_contains_aqi_and_category() {
        let output = format_air_json("London", &sample_air()).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["us_aqi"].as_i64().unwrap(), 35);
        assert_eq!(parsed["us_aqi_category"].as_str().unwrap(), "Good");
        assert_eq!(parsed["european_aqi"].as_i64().unwrap(), 22);
    }

    #[test]
    fn test_air_json_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: crate::types::AirQualityResponse = serde_json::from_str(&body).unwrap();
        let output = format_air_json("London, England, United Kingdom", &air).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));
        assert_eq!(parsed["location"].as_str().unwrap(), "London, England, United Kingdom");
        assert!((parsed["pm2_5"].as_f64().unwrap() - 8.2).abs() < 0.001);
        assert_eq!(parsed["us_aqi_category"].as_str().unwrap(), "Good");
    }

    #[test]
    fn test_format_air_json_all_fields_from_fixture() {
        // Verify that format_air_json produces correct values for every field it
        // emits when built from the air fixture — closing the gap where
        // test_air_json_from_fixture only checked location, pm2_5, and
        // us_aqi_category while leaving time, pm2_5_unit, pm10, pm10_unit,
        // us_aqi (raw value), and european_aqi unvalidated against real fixture data.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: crate::types::AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = format_air_json(&display_name, &air).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output)
            .unwrap_or_else(|e| panic!("not valid JSON: {e}\n{output}"));

        // location field
        assert_eq!(
            parsed["location"].as_str().unwrap(),
            display_name,
            "location field should match geocoded display name"
        );

        // time field
        assert_eq!(
            parsed["time"].as_str().unwrap(),
            "2026-04-18T18:00",
            "time field should match the fixture measurement timestamp"
        );

        // PM2.5 value and unit
        assert!(
            (parsed["pm2_5"].as_f64().unwrap() - 8.2).abs() < 0.001,
            "pm2_5 field should be 8.2 μg/m³ from fixture, got: {}",
            parsed["pm2_5"]
        );
        assert_eq!(
            parsed["pm2_5_unit"].as_str().unwrap(),
            "\u{03bc}g/m\u{00b3}",
            "pm2_5_unit should be μg/m³"
        );

        // PM10 value and unit
        assert!(
            (parsed["pm10"].as_f64().unwrap() - 14.7).abs() < 0.001,
            "pm10 field should be 14.7 μg/m³ from fixture, got: {}",
            parsed["pm10"]
        );
        assert_eq!(
            parsed["pm10_unit"].as_str().unwrap(),
            "\u{03bc}g/m\u{00b3}",
            "pm10_unit should be μg/m³"
        );

        // US AQI: raw integer value and category string
        assert_eq!(
            parsed["us_aqi"].as_i64().unwrap(),
            35,
            "us_aqi field should be 35 from fixture"
        );
        assert_eq!(
            parsed["us_aqi_category"].as_str().unwrap(),
            "Good",
            "us_aqi_category should be Good for AQI 35"
        );

        // European AQI
        assert_eq!(
            parsed["european_aqi"].as_i64().unwrap(),
            22,
            "european_aqi field should be 22 from fixture"
        );
    }
}

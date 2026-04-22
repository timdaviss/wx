use crate::types::{us_aqi_category, weather_description, AirQualityResponse, CurrentWeatherResponse, ForecastResponse, MarineResponse};

/// Format current weather as a CSV string.
///
/// Outputs a header row followed by a single data row with the location,
/// time, weather code, description, temperature, humidity, and wind speed.
/// Fields that contain commas are quoted per RFC 4180.
pub fn format_current_csv(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    format!(
        "location,time,weather_code,description,\
         temperature,temperature_unit,humidity,humidity_unit,\
         wind_speed,wind_speed_unit\n\
         {loc},{time},{code},{desc},{temp},{t_unit},{hum},{h_unit},{wind},{w_unit}\n",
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
    )
}

/// Format a multi-day forecast as a CSV string.
///
/// Outputs a header row followed by one data row per forecast day with
/// the location, date, weather code, description, max/min temperatures,
/// precipitation, and maximum wind speed.
pub fn format_forecast_csv(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;

    let mut out = String::new();
    // Header row
    out.push_str("location,date,weather_code,description,");
    out.push_str("temperature_max,temperature_min,temperature_unit,");
    out.push_str("precipitation,precipitation_unit,wind_speed_max,wind_speed_unit\n");

    let loc = escape_csv(location);
    let t_unit = escape_csv(&units.temperature_2m_max);
    let p_unit = escape_csv(&units.precipitation_sum);
    let w_unit = escape_csv(&units.wind_speed_10m_max);

    for day in daily.days() {
        let description = weather_description(day.weather_code);
        out.push_str(&format!(
            "{loc},{date},{code},{desc},{t_max},{t_min},{t_unit},{precip},{p_unit},{wind},{w_unit}\n",
            date = day.date,
            code = day.weather_code,
            desc = escape_csv(description),
            t_max = day.temperature_2m_max,
            t_min = day.temperature_2m_min,
            precip = day.precipitation_sum,
            wind = day.wind_speed_10m_max,
        ));
    }

    out
}

/// Format hourly marine conditions as a CSV string.
///
/// Outputs a header row followed by one data row per hour with the location,
/// timestamp, wave height, wave period, and wave direction.
/// Fields that contain commas are quoted per RFC 4180.
pub fn format_marine_csv(location: &str, marine: &MarineResponse) -> String {
    let hourly = &marine.hourly;
    let units = &marine.hourly_units;

    let mut out = String::new();
    // Header row
    out.push_str(
        "location,time,wave_height,wave_height_unit,wave_period,wave_period_unit,wave_direction,wave_direction_unit\n",
    );

    let loc = escape_csv(location);
    let ht_unit = escape_csv(&units.wave_height);
    let per_unit = escape_csv(&units.wave_period);
    let dir_unit = escape_csv(&units.wave_direction);

    for hour in hourly.hours() {
        out.push_str(&format!(
            "{loc},{time},{height},{ht_unit},{period},{per_unit},{direction},{dir_unit}\n",
            time = hour.time,
            height = hour.wave_height,
            period = hour.wave_period,
            direction = hour.wave_direction,
        ));
    }

    out
}

/// Format current air quality as a CSV string.
///
/// Outputs a header row followed by a single data row with the location,
/// time, PM2.5, PM10, US AQI, AQI category, and European AQI.
/// Fields that contain commas are quoted per RFC 4180.
pub fn format_air_csv(location: &str, air: &AirQualityResponse) -> String {
    let current = &air.current;
    let units = &air.current_units;
    let category = us_aqi_category(current.us_aqi);

    format!(
        "location,time,pm2_5,pm2_5_unit,pm10,pm10_unit,us_aqi,us_aqi_category,european_aqi\n\
         {loc},{time},{pm2_5},{pm2_5_unit},{pm10},{pm10_unit},{us_aqi},{category},{european_aqi}\n",
        loc = escape_csv(location),
        time = current.time,
        pm2_5 = current.pm2_5,
        pm2_5_unit = escape_csv(&units.pm2_5),
        pm10 = current.pm10,
        pm10_unit = escape_csv(&units.pm10),
        us_aqi = current.us_aqi,
        category = escape_csv(category),
        european_aqi = current.european_aqi,
    )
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
    fn test_format_current_csv_imperial_from_fixture() {
        // Verify that format_current_csv emits °F as the temperature unit,
        // mp/h as the wind speed unit, and the correct imperial values
        // (60.4 °F, 8.5 mp/h) when built from the imperial fixture —
        // closing the gap where format_current_csv was only tested against
        // the metric fixture and had no corresponding fixture-backed test
        // for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/now_london_imperial.json")
            .expect("fixture now_london_imperial.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_csv("London", &weather);
        let lines: Vec<&str> = output.lines().collect();
        // header + 1 data row
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(output.contains("60.4"), "should contain °F temperature from fixture");
        assert!(output.contains("8.5"), "should contain mp/h wind speed from fixture");
        assert!(output.contains("\u{b0}F"), "temperature unit should be °F");
        assert!(output.contains("mp/h"), "wind speed unit should be mp/h");
        assert!(output.contains("Partly cloudy"), "should contain weather description");
        assert!(output.contains("2026-04-18T18:00"), "should contain observation timestamp");
        // header and data row must have the same number of comma-separated fields
        let header_count = lines[0].split(',').count();
        let data_count = lines[1].split(',').count();
        assert_eq!(header_count, data_count, "header and data rows should have the same field count");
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

    #[test]
    fn test_format_forecast_csv_imperial_from_fixture() {
        // Verify that format_forecast_csv emits °F as the temperature unit,
        // mp/h as the wind speed unit, inch as the precipitation unit, and the
        // correct imperial values (63.3 °F max, 48.6 °F min, 0.17 inch,
        // 15.1 mp/h) when built from the imperial fixture — closing the gap
        // where format_forecast_csv was tested against the metric fixture but
        // had no corresponding fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
            .expect("fixture forecast_london_imperial.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_csv("London", &forecast);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 day rows
        assert_eq!(lines.len(), 4, "expected header + 3 day rows");
        // temperature unit
        assert!(output.contains("\u{b0}F"), "temperature unit should be °F");
        // wind speed unit
        assert!(output.contains("mp/h"), "wind speed unit should be mp/h");
        // precipitation unit
        assert!(output.contains("inch"), "precipitation unit should be inch");
        // correct imperial values
        assert!(output.contains("63.3"), "should contain max temp 63.3 °F from fixture");
        assert!(output.contains("48.6"), "should contain min temp 48.6 °F from fixture");
        assert!(output.contains("0.17"), "should contain precipitation 0.17 inch from fixture");
        assert!(output.contains("15.1"), "should contain wind speed 15.1 mp/h from fixture");
        // all three dates
        assert!(output.contains("2026-04-18"), "should contain first date from fixture");
        assert!(output.contains("2026-04-19"), "should contain second date from fixture");
        assert!(output.contains("2026-04-20"), "should contain third date from fixture");
        // all three weather descriptions
        assert!(output.contains("Partly cloudy"), "should contain day 1 description");
        assert!(output.contains("Slight rain"), "should contain day 2 description");
        assert!(output.contains("Overcast"), "should contain day 3 description");
        // header and every data row must have the same field count
        let mut line_iter = lines.iter();
        let header_count = line_iter.next().unwrap().split(',').count();
        for line in line_iter {
            assert_eq!(
                line.split(',').count(),
                header_count,
                "all rows should have the same field count"
            );
        }
    }

    // ── format_marine_csv ──────────────────────────────────────────────────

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
    fn test_marine_csv_has_header_row() {
        let output = format_marine_csv("London", &sample_marine());
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "header should contain 'location'");
        assert!(first_line.contains("wave_height"), "header should contain 'wave_height'");
        assert!(first_line.contains("wave_period"), "header should contain 'wave_period'");
        assert!(first_line.contains("wave_direction"), "header should contain 'wave_direction'");
    }

    #[test]
    fn test_marine_csv_row_count() {
        let output = format_marine_csv("London", &sample_marine());
        let lines: Vec<&str> = output.lines().collect();
        // header + 2 hour rows
        assert_eq!(lines.len(), 3, "expected header + 2 hour rows");
    }

    #[test]
    fn test_marine_csv_contains_wave_values() {
        let output = format_marine_csv("London", &sample_marine());
        assert!(output.contains("1.2"), "should contain wave height");
        assert!(output.contains("6.5"), "should contain wave period");
        assert!(output.contains("240"), "should contain wave direction");
    }

    #[test]
    fn test_marine_csv_contains_timestamp() {
        let output = format_marine_csv("London", &sample_marine());
        assert!(output.contains("2026-04-18T00:00"), "should contain first timestamp");
    }

    #[test]
    fn test_marine_csv_field_count_consistent() {
        let output = format_marine_csv("London", &sample_marine());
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

    #[test]
    fn test_marine_csv_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine_csv("London, England, United Kingdom", &marine);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 hour rows
        assert_eq!(lines.len(), 4, "expected header + 3 hour rows");
        assert!(output.contains("1.2"), "should contain wave height from fixture");
        assert!(output.contains("2026-04-18T00:00"), "should contain timestamp from fixture");
    }

    #[test]
    fn test_format_marine_csv_imperial_from_fixture() {
        // Verify that format_marine_csv emits `ft` as the wave height unit,
        // correct imperial values (3.9, 3.6, 3.3 ft), unchanged wave period
        // unit (`s`), all three timestamps, and consistent header/data field
        // counts when built from the imperial marine fixture — closing the gap
        // where format_marine_csv in the CSV formatter was only tested against
        // the metric fixture and had no corresponding fixture-backed test for
        // imperial units.
        let body = std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
            .expect("fixture marine_london_imperial.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        // Use a comma-free location name for field-count assertions so a naive
        // split(',') gives the same count in the header and in each data row.
        let output = format_marine_csv("London", &marine);
        let lines: Vec<&str> = output.lines().collect();
        // header + 3 hour rows
        assert_eq!(lines.len(), 4, "expected header + 3 hour rows from imperial fixture");
        // wave height unit must be ft, not m
        assert!(
            output.contains(",ft,"),
            "CSV output should contain ft as wave height unit in imperial mode"
        );
        // all three imperial wave height values
        assert!(
            lines[1].contains("3.9"),
            "first data row should contain wave height 3.9 ft"
        );
        assert!(
            lines[2].contains("3.6"),
            "second data row should contain wave height 3.6 ft"
        );
        assert!(
            lines[3].contains("3.3"),
            "third data row should contain wave height 3.3 ft"
        );
        // wave period unit is unchanged between unit systems
        assert!(
            output.contains(",s,"),
            "CSV output should contain s as wave period unit"
        );
        // all three timestamps
        assert!(
            lines[1].contains("2026-04-18T00:00"),
            "first data row should contain the first timestamp"
        );
        assert!(
            lines[2].contains("2026-04-18T01:00"),
            "second data row should contain the second timestamp"
        );
        assert!(
            lines[3].contains("2026-04-18T02:00"),
            "third data row should contain the third timestamp"
        );
        // header and every data row must have the same field count
        // (location has no commas so split(',') gives a consistent count)
        let header_count = lines[0].split(',').count();
        for (i, line) in lines[1..].iter().enumerate() {
            assert_eq!(
                line.split(',').count(),
                header_count,
                "data row {} should have the same field count as the header",
                i + 1
            );
        }
    }

    // ── format_air_csv ─────────────────────────────────────────────────────────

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
    fn test_air_csv_has_header_row() {
        let output = format_air_csv("London", &sample_air());
        let first_line = output.lines().next().unwrap();
        assert!(first_line.contains("location"), "header should contain 'location'");
        assert!(first_line.contains("pm2_5"), "header should contain 'pm2_5'");
        assert!(first_line.contains("us_aqi"), "header should contain 'us_aqi'");
        assert!(first_line.contains("european_aqi"), "header should contain 'european_aqi'");
    }

    #[test]
    fn test_air_csv_has_data_row() {
        let output = format_air_csv("London", &sample_air());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
    }

    #[test]
    fn test_air_csv_contains_pm_values() {
        let output = format_air_csv("London", &sample_air());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("8.2"), "data row should contain PM2.5");
        assert!(data.contains("14.7"), "data row should contain PM10");
    }

    #[test]
    fn test_air_csv_contains_aqi_and_category() {
        let output = format_air_csv("London", &sample_air());
        let data = output.lines().nth(1).unwrap();
        assert!(data.contains("35"), "data row should contain US AQI");
        assert!(data.contains("Good"), "data row should contain AQI category");
        assert!(data.contains("22"), "data row should contain European AQI");
    }

    #[test]
    fn test_air_csv_field_count_consistent() {
        let output = format_air_csv("London", &sample_air());
        let header_count = output.lines().next().unwrap().split(',').count();
        let data_count = output.lines().nth(1).unwrap().split(',').count();
        assert_eq!(
            header_count, data_count,
            "header and data rows should have the same number of fields"
        );
    }

    #[test]
    fn test_air_csv_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: crate::types::AirQualityResponse = serde_json::from_str(&body).unwrap();
        let output = format_air_csv("London, England, United Kingdom", &air);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 2, "expected header + 1 data row");
        assert!(output.contains("8.2"), "should contain PM2.5 from fixture");
        assert!(output.contains("35"), "should contain US AQI from fixture");
    }
}

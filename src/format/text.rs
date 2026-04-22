use crate::types::{us_aqi_category, weather_description, AirQualityResponse, CurrentWeatherResponse, ForecastResponse, MarineResponse};

/// Format current weather as human-readable text.
///
/// Outputs the location, weather description, temperature, humidity,
/// wind speed, and the observation timestamp — matching the fields
/// present in the JSON and CSV formatters.
pub fn format_current(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    format!(
        "{location}\n\
         {description}\n\
         Temperature: {}{}\n\
         Humidity:    {}{}\n\
         Wind:        {}{}\n\
         Time:        {}\n",
        current.temperature_2m,
        units.temperature_2m,
        current.relative_humidity_2m,
        units.relative_humidity_2m,
        current.wind_speed_10m,
        units.wind_speed_10m,
        current.time,
    )
}

/// Format a multi-day forecast as human-readable text.
///
/// Outputs one line per day with date, description, high/low temperatures,
/// precipitation, and maximum wind speed.  The description column is padded
/// to the width of the longest description in the data so columns stay
/// aligned regardless of the weather codes present.
pub fn format_forecast(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;
    let t_unit = &units.temperature_2m_max;
    let p_unit = &units.precipitation_sum;
    let w_unit = &units.wind_speed_10m_max;

    // Compute the width needed for the description column from the actual data
    // so the temperature columns stay aligned even for long descriptions like
    // "Thunderstorm with heavy hail" (28 chars).
    let desc_width = daily
        .weather_code
        .iter()
        .map(|&code| weather_description(code).len())
        .max()
        .unwrap_or(0);

    let mut out = format!("{location}\n");

    for day in daily.days() {
        let description = weather_description(day.weather_code);
        out.push_str(&format!(
            "{date}  {description:<desc_width$}  {t_max}{t_unit} / {t_min}{t_unit}  \
             Precip: {precip}{p_unit}  Wind: {wind}{w_unit}\n",
            date = day.date,
            t_max = day.temperature_2m_max,
            t_min = day.temperature_2m_min,
            precip = day.precipitation_sum,
            wind = day.wind_speed_10m_max,
        ));
    }

    out
}

/// Format hourly marine conditions as human-readable text.
///
/// Outputs a header row, a units row, and one row per hour with the
/// timestamp, wave height, wave period, and wave direction.  The time
/// column is sized to the longest timestamp in the data so that longer
/// timestamps (e.g. with timezone offsets) never overflow the column.
pub fn format_marine(location: &str, marine: &MarineResponse) -> String {
    let hourly = &marine.hourly;
    let units = &marine.hourly_units;

    // Compute the time column width from the actual data so that longer
    // timestamps never overflow (mirrors the desc_width approach in
    // format_forecast).
    let time_width = hourly
        .time
        .iter()
        .map(|t| t.len())
        .max()
        .unwrap_or(0)
        .max("Time".len());

    let mut out = format!("Marine Conditions — {location}\n");
    out.push_str(&format!(
        "{:<time_width$} {:>8} {:>8} {:>10}\n",
        "Time", "Wave Ht", "Period", "Direction"
    ));
    out.push_str(&format!(
        "{:<time_width$} {:>8} {:>8} {:>10}\n",
        "",
        units.wave_height,
        units.wave_period,
        units.wave_direction,
    ));

    for hour in hourly.hours() {
        out.push_str(&format!(
            "{:<time_width$} {:>8.1} {:>8.1} {:>10.0}\n",
            hour.time, hour.wave_height, hour.wave_period, hour.wave_direction,
        ));
    }
    out
}

/// Format current air quality as human-readable text.
///
/// Outputs the location, timestamp, PM2.5, PM10, US AQI with category,
/// and European AQI.
pub fn format_air(location: &str, air: &AirQualityResponse) -> String {
    let category = us_aqi_category(air.current.us_aqi);
    format!(
        "Air Quality — {location} ({})\
\nPM2.5:        {:.1} {}\
\nPM10:         {:.1} {}\
\nUS AQI:       {} ({})\
\nEuropean AQI: {}\
\n",
        air.current.time,
        air.current.pm2_5,
        air.current_units.pm2_5,
        air.current.pm10,
        air.current_units.pm10,
        air.current.us_aqi,
        category,
        air.current.european_aqi,
    )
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

    #[test]
    fn test_format_current_contains_time() {
        let output = format_current("London", &sample_weather());
        assert!(output.contains("2025-01-15T14:00"), "output should contain observation time");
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

    #[test]
    fn test_format_forecast_long_description_aligns_columns() {
        // Weather code 99 → "Thunderstorm with heavy hail" (28 chars), which is
        // longer than the old hardcoded width of 22.  With dynamic desc_width,
        // the temperature column must start at the same character position for
        // every row — verified by finding the "/" separator at an equal offset.
        let forecast = ForecastResponse {
            daily: DailyWeather {
                time: vec!["2026-04-18".to_string(), "2026-04-19".to_string()],
                weather_code: vec![2, 99], // "Partly cloudy" (13) vs "Thunderstorm with heavy hail" (28)
                temperature_2m_max: vec![17.4, 14.1],
                temperature_2m_min: vec![9.2, 10.5],
                precipitation_sum: vec![0.0, 4.2],
                wind_speed_10m_max: vec![18.5, 24.3],
            },
            daily_units: DailyWeatherUnits {
                temperature_2m_max: "\u{b0}C".to_string(),
                temperature_2m_min: "\u{b0}C".to_string(),
                precipitation_sum: "mm".to_string(),
                wind_speed_10m_max: "km/h".to_string(),
            },
        };
        let output = format_forecast("London", &forecast);
        let lines: Vec<&str> = output.lines().collect();
        // lines[0] = location, lines[1] and lines[2] = data rows
        let slash_pos_1 = lines[1].find('/').expect("day 1 row should contain '/'" );
        let slash_pos_2 = lines[2].find('/').expect("day 2 row should contain '/'" );
        assert_eq!(
            slash_pos_1,
            slash_pos_2,
            "'/' separating high/low should appear at the same column in every row; \
             got {slash_pos_1} vs {slash_pos_2}\nrow 1: {}\nrow 2: {}",
            lines[1],
            lines[2],
        );
    }

    // ── format_marine tests ───────────────────────────────────────────────────

    fn sample_marine() -> crate::types::MarineResponse {
        use crate::types::{MarineHourly, MarineHourlyUnits, MarineResponse};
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
    fn test_format_marine_contains_location() {
        let output = format_marine("London, England, United Kingdom", &sample_marine());
        assert!(
            output.contains("London"),
            "output should contain location name"
        );
    }

    #[test]
    fn test_format_marine_contains_wave_height() {
        let output = format_marine("London", &sample_marine());
        assert!(output.contains("1.2"), "output should contain wave height 1.2");
    }

    #[test]
    fn test_format_marine_contains_wave_period() {
        let output = format_marine("London", &sample_marine());
        assert!(output.contains("6.5"), "output should contain wave period 6.5");
    }

    #[test]
    fn test_format_marine_contains_timestamp() {
        let output = format_marine("London", &sample_marine());
        assert!(
            output.contains("2026-04-18T00:00"),
            "output should contain first timestamp"
        );
    }

    #[test]
    fn test_format_marine_row_count() {
        let output = format_marine("London", &sample_marine());
        // 1 title + 1 column header + 1 units row + 2 data rows = 5 lines
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 5, "expected 5 lines, got:\n{output}");
    }

    #[test]
    fn test_format_forecast_imperial_from_fixture() {
        // Verify format_forecast produces the expected imperial unit strings
        // (°F, mp/h, inch) and values when built from the imperial forecast
        // fixture — the symmetric counterpart to test_format_forecast_from_fixture,
        // closing the gap where the imperial forecast text path was only covered
        // in commands/forecast.rs and not directly in the format layer.
        let body = std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
            .expect("fixture forecast_london_imperial.json");
        let forecast: crate::types::ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast("London, England, United Kingdom", &forecast);
        assert!(output.contains("London"), "should contain location from imperial fixture");
        assert!(output.contains("2026-04-18"), "should contain first date from imperial fixture");
        assert!(output.contains("2026-04-19"), "should contain second date from imperial fixture");
        assert!(output.contains("2026-04-20"), "should contain third date from imperial fixture");
        assert!(output.contains("63.3"), "should contain day 1 max temp 63.3 °F from imperial fixture");
        assert!(output.contains("48.6"), "should contain day 1 min temp 48.6 °F from imperial fixture");
        assert!(output.contains("\u{b0}F"), "should contain °F temperature unit from imperial fixture");
        assert!(output.contains("0.17"), "should contain day 2 precipitation 0.17 inch from imperial fixture");
        assert!(output.contains("inch"), "should contain inch precipitation unit from imperial fixture");
        assert!(output.contains("15.1"), "should contain day 2 max wind 15.1 mp/h from imperial fixture");
        assert!(output.contains("mp/h"), "should contain mp/h wind unit from imperial fixture");
        assert!(output.contains("Partly cloudy"), "should contain description for code 2");
        assert!(output.contains("Slight rain"), "should contain description for code 61");
        assert!(output.contains("Overcast"), "should contain description for code 3");
    }

    #[test]
    fn test_format_forecast_from_fixture() {
        // Verify format_forecast produces the expected values when built from
        // the real forecast fixture — the symmetric counterpart to
        // test_format_marine_from_fixture and test_format_air_from_fixture,
        // closing the gap where forecast text output was only tested with
        // inline sample data and never against the recorded fixture.
        let body = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        let forecast: crate::types::ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast("London, England, United Kingdom", &forecast);
        assert!(output.contains("London"), "should contain location from fixture");
        assert!(output.contains("2026-04-18"), "should contain first date from fixture");
        assert!(output.contains("2026-04-19"), "should contain second date from fixture");
        assert!(output.contains("2026-04-20"), "should contain third date from fixture");
        assert!(output.contains("17.4"), "should contain max temp 17.4 from fixture");
        assert!(output.contains("9.2"), "should contain min temp 9.2 from fixture");
        assert!(output.contains("\u{b0}C"), "should contain temperature unit \u{b0}C from fixture");
        assert!(output.contains("4.2"), "should contain precipitation 4.2 mm from fixture");
        assert!(output.contains("mm"), "should contain precipitation unit mm from fixture");
        assert!(output.contains("24.3"), "should contain max wind speed 24.3 from fixture");
        assert!(output.contains("km/h"), "should contain wind unit km/h from fixture");
        assert!(output.contains("Partly cloudy"), "should contain description for code 2");
        assert!(output.contains("Slight rain"), "should contain description for code 61");
        assert!(output.contains("Overcast"), "should contain description for code 3");
    }

    #[test]
    fn test_format_marine_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        let marine: crate::types::MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine("London", &marine);
        assert!(output.contains("1.2"), "should contain wave height from fixture");
        assert!(output.contains("6.5"), "should contain wave period from fixture");
    }

    #[test]
    fn test_format_marine_imperial_from_fixture() {
        // Verify format_marine produces the expected imperial unit string (ft)
        // and correct wave height values when built from the imperial marine
        // fixture — closing the gap where format_marine in the text formatter
        // was tested against the metric fixture but had no corresponding
        // fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
            .expect("fixture marine_london_imperial.json");
        let marine: crate::types::MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine("London, England, United Kingdom", &marine);
        assert!(output.contains("London"), "should contain location from imperial fixture");
        assert!(output.contains("ft"), "should contain ft wave height unit from imperial fixture");
        assert!(output.contains("3.9"), "should contain wave height 3.9 ft from imperial fixture");
        assert!(output.contains("3.6"), "should contain wave height 3.6 ft from imperial fixture");
        assert!(output.contains("3.3"), "should contain wave height 3.3 ft from imperial fixture");
        assert!(output.contains("6.5"), "should contain wave period 6.5 s from imperial fixture");
        assert!(output.contains("s"), "should contain wave period unit s from imperial fixture");
        assert!(
            output.contains("2026-04-18T00:00"),
            "should contain first timestamp from imperial fixture"
        );
        assert!(
            output.contains("2026-04-18T01:00"),
            "should contain second timestamp from imperial fixture"
        );
        assert!(
            output.contains("2026-04-18T02:00"),
            "should contain third timestamp from imperial fixture"
        );
        // Verify row count: 1 title + 1 column header + 1 units row + 3 data rows = 6
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 6, "expected 6 lines (title + header + units + 3 data rows), got:\n{output}");
    }

    #[test]
    fn test_format_marine_time_column_adapts_to_long_timestamps() {
        // When timestamps are longer than the typical 16-char ISO format,
        // the time column must widen so the subsequent columns are not pushed
        // out of alignment.  Verify by checking that the "Wave Ht" header and
        // the wave-height value start at the same character position in their
        // respective rows.
        use crate::types::{MarineHourly, MarineHourlyUnits, MarineResponse};
        let long_ts = "2026-04-18T00:00:00+00:00"; // 25 chars — longer than default 16
        let marine = MarineResponse {
            hourly: MarineHourly {
                time: vec![long_ts.to_string(), "2026-04-18T01:00:00+00:00".to_string()],
                wave_height: vec![1.2, 1.1],
                wave_period: vec![6.5, 6.3],
                wave_direction: vec![240.0, 238.0],
            },
            hourly_units: MarineHourlyUnits {
                wave_height: "m".to_string(),
                wave_period: "s".to_string(),
                wave_direction: "\u{b0}".to_string(),
            },
        };
        let output = format_marine("London", &marine);
        let lines: Vec<&str> = output.lines().collect();
        // line 0 = title, line 1 = header, line 2 = units, lines 3+ = data
        let header_line = lines[1];
        let data_line = lines[3];
        // "Wave Ht" in the header and the wave-height value in the data row
        // must start at the same column position.
        let wh_header_pos = header_line
            .find("Wave Ht")
            .expect("header should contain 'Wave Ht'");
        let wh_data_pos = data_line
            .find("1.2")
            .expect("data row should contain wave height 1.2");
        // The value is right-aligned within an 8-char field; "Wave Ht" (7 chars)
        // starts at the field boundary and "1.2" (3 chars) is at field end - 3.
        // Both positions must be ≥ the length of the long timestamp, confirming
        // the time column was widened.
        assert!(
            wh_header_pos >= long_ts.len(),
            "'Wave Ht' header must start at or after the long timestamp length \
             ({} chars), but was at column {wh_header_pos}",
            long_ts.len()
        );
        assert!(
            wh_data_pos >= long_ts.len(),
            "wave height value must start at or after the long timestamp length \
             ({} chars), but was at column {wh_data_pos}",
            long_ts.len()
        );
    }

    // ── format_air tests ──────────────────────────────────────────────────────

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
    fn test_format_air_contains_location() {
        let output = format_air("London, England, United Kingdom", &sample_air());
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_format_air_contains_pm_values() {
        let output = format_air("London", &sample_air());
        assert!(output.contains("8.2"), "output should contain PM2.5 value");
        assert!(output.contains("14.7"), "output should contain PM10 value");
    }

    #[test]
    fn test_format_air_contains_aqi_and_category() {
        let output = format_air("London", &sample_air());
        assert!(output.contains("35"), "output should contain US AQI value");
        assert!(output.contains("Good"), "output should contain AQI category");
        assert!(output.contains("22"), "output should contain European AQI value");
    }

    #[test]
    fn test_format_air_contains_timestamp() {
        let output = format_air("London", &sample_air());
        assert!(output.contains("2026-04-18T18:00"), "output should contain measurement time");
    }

    #[test]
    fn test_format_air_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: crate::types::AirQualityResponse = serde_json::from_str(&body).unwrap();
        let output = format_air("London", &air);
        assert!(output.contains("8.2"), "should contain PM2.5 from fixture");
        assert!(output.contains("14.7"), "should contain PM10 from fixture");
        assert!(output.contains("35"), "should contain US AQI from fixture");
    }
}

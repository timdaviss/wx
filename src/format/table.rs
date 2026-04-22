use crate::types::{weather_description, CurrentWeatherResponse, ForecastResponse};

/// Format current weather as an aligned two-column table.
///
/// Each row contains a label on the left and the value on the right,
/// with labels padded to a consistent width so the values line up.
///
/// Example output:
/// ```text
/// London, England, United Kingdom
/// ─────────────────────────────────
/// Condition    Partly cloudy
/// Temperature  15.8 °C
/// Humidity     38 %
/// Wind         13.7 km/h
/// Time         2026-04-18T18:00
/// ```
pub fn format_current_table(location: &str, weather: &CurrentWeatherResponse) -> String {
    let current = &weather.current;
    let units = &weather.current_units;
    let description = weather_description(current.weather_code);

    let rows: &[(&str, String)] = &[
        ("Condition", description.to_string()),
        (
            "Temperature",
            format!("{} {}", current.temperature_2m, units.temperature_2m),
        ),
        (
            "Humidity",
            format!("{} {}", current.relative_humidity_2m, units.relative_humidity_2m),
        ),
        (
            "Wind",
            format!("{} {}", current.wind_speed_10m, units.wind_speed_10m),
        ),
        ("Time", current.time.clone()),
    ];

    let label_width = rows.iter().map(|(lbl, _)| lbl.len()).max().unwrap_or(0);
    let separator_width = label_width + 2 + rows.iter().map(|(_, val)| val.len()).max().unwrap_or(0);

    let mut out = format!("{location}\n");
    out.push_str(&"─".repeat(separator_width));
    out.push('\n');

    for (label, value) in rows {
        out.push_str(&format!("{label:<label_width$}  {value}\n"));
    }

    out
}

/// Format a multi-day forecast as a padded columnar table.
///
/// The table has a header row and a separator line, followed by one row per
/// forecast day. Column widths are computed from the actual data so values
/// never overflow their column.
///
/// Example output:
/// ```text
/// London, England, United Kingdom
/// Date        Description             High     Low      Precip   Wind
/// ──────────────────────────────────────────────────────────────────────
/// 2026-04-18  Partly cloudy           17.4 °C  9.2 °C   0.0 mm  18.5 km/h
/// 2026-04-19  Slight rain             14.1 °C  10.5 °C  4.2 mm  24.3 km/h
/// 2026-04-20  Overcast                12.8 °C  8.7 °C   1.1 mm  15.9 km/h
/// ```
pub fn format_forecast_table(location: &str, forecast: &ForecastResponse) -> String {
    let daily = &forecast.daily;
    let units = &forecast.daily_units;
    let days = daily.time.len();

    // Pre-render every cell value.
    let dates: Vec<&str> = daily.time.iter().map(String::as_str).collect();
    let descriptions: Vec<&str> = daily
        .weather_code
        .iter()
        .map(|&c| weather_description(c))
        .collect();
    let highs: Vec<String> = daily
        .temperature_2m_max
        .iter()
        .map(|t| format!("{t} {}", units.temperature_2m_max))
        .collect();
    let lows: Vec<String> = daily
        .temperature_2m_min
        .iter()
        .map(|t| format!("{t} {}", units.temperature_2m_min))
        .collect();
    let precips: Vec<String> = daily
        .precipitation_sum
        .iter()
        .map(|p| format!("{p} {}", units.precipitation_sum))
        .collect();
    let winds: Vec<String> = daily
        .wind_speed_10m_max
        .iter()
        .map(|w| format!("{w} {}", units.wind_speed_10m_max))
        .collect();

    // Compute column widths as max(header, data values).
    let w_date = column_width("Date", dates.iter().map(|s| s.len()));
    let w_desc = column_width("Description", descriptions.iter().map(|s| s.len()));
    let w_high = column_width("High", highs.iter().map(|s| s.len()));
    let w_low = column_width("Low", lows.iter().map(|s| s.len()));
    let w_precip = column_width("Precip", precips.iter().map(|s| s.len()));
    // Last column — no right-padding needed.
    let _w_wind = column_width("Wind", winds.iter().map(|s| s.len()));

    let separator_total = w_date + 2 + w_desc + 2 + w_high + 2 + w_low + 2 + w_precip + 2 + _w_wind;

    let mut out = format!("{location}\n");
    // Header row
    out.push_str(&format!(
        "{:<w_date$}  {:<w_desc$}  {:<w_high$}  {:<w_low$}  {:<w_precip$}  Wind\n",
        "Date", "Description", "High", "Low", "Precip",
    ));
    out.push_str(&"─".repeat(separator_total));
    out.push('\n');

    for i in 0..days {
        out.push_str(&format!(
            "{:<w_date$}  {:<w_desc$}  {:<w_high$}  {:<w_low$}  {:<w_precip$}  {}\n",
            dates[i],
            descriptions[i],
            highs[i],
            lows[i],
            precips[i],
            winds[i],
        ));
    }

    out
}

/// Return `max(header.len(), max(data))`, falling back to `header.len()`.
fn column_width(header: &str, data: impl Iterator<Item = usize>) -> usize {
    data.fold(header.len(), |acc, n| acc.max(n))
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

    // ── format_current_table ──────────────────────────────────────────────────

    #[test]
    fn test_current_table_contains_location() {
        let output = format_current_table("London, England, United Kingdom", &sample_current());
        assert!(
            output.contains("London, England, United Kingdom"),
            "output should contain location"
        );
    }

    #[test]
    fn test_current_table_contains_description() {
        let output = format_current_table("London", &sample_current());
        assert!(output.contains("Partly cloudy"), "output should contain description");
    }

    #[test]
    fn test_current_table_contains_temperature() {
        let output = format_current_table("London", &sample_current());
        assert!(output.contains("15.8"), "output should contain temperature value");
        assert!(output.contains("°C"), "output should contain temperature unit");
    }

    #[test]
    fn test_current_table_contains_humidity() {
        let output = format_current_table("London", &sample_current());
        assert!(output.contains("38"), "output should contain humidity value");
        assert!(output.contains("%"), "output should contain humidity unit");
    }

    #[test]
    fn test_current_table_contains_wind() {
        let output = format_current_table("London", &sample_current());
        assert!(output.contains("13.7"), "output should contain wind speed value");
        assert!(output.contains("km/h"), "output should contain wind speed unit");
    }

    #[test]
    fn test_current_table_contains_time() {
        let output = format_current_table("London", &sample_current());
        assert!(
            output.contains("2026-04-18T18:00"),
            "output should contain observation time"
        );
    }

    #[test]
    fn test_current_table_has_separator() {
        let output = format_current_table("London", &sample_current());
        assert!(output.contains('─'), "output should contain a separator line");
    }

    #[test]
    fn test_current_table_labels_are_aligned() {
        // Every data line (after the separator) should be at least as wide as
        // `label_width + 2` so that values start at the same column.
        // We verify this by confirming that char position `label_width` in every
        // row is a space (part of the two-space gap between label and value).
        let output = format_current_table("London", &sample_current());
        let lines: Vec<&str> = output.lines().collect();
        // line 0 = location, line 1 = separator, lines 2.. = data
        let data_lines: Vec<&str> = lines.into_iter().skip(2).collect();
        // The longest label is "Temperature" (11 chars).
        let label_width = 11_usize;
        for line in &data_lines {
            let ch = line.chars().nth(label_width).unwrap_or('X');
            assert_eq!(
                ch, ' ',
                "char at index {label_width} should be a space (gap after label), got {ch:?} in {line:?}"
            );
        }
    }

    #[test]
    fn test_current_table_line_count() {
        // location + separator + 5 data rows = 7 lines
        let output = format_current_table("London", &sample_current());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 7, "expected 7 lines: location + separator + 5 rows");
    }

    // ── format_forecast_table ─────────────────────────────────────────────────

    #[test]
    fn test_forecast_table_contains_location() {
        let output = format_forecast_table("London, England, United Kingdom", &sample_forecast());
        assert!(
            output.contains("London, England, United Kingdom"),
            "output should contain location"
        );
    }

    #[test]
    fn test_forecast_table_has_header_row() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("Date"), "header should contain 'Date'");
        assert!(output.contains("Description"), "header should contain 'Description'");
        assert!(output.contains("High"), "header should contain 'High'");
        assert!(output.contains("Low"), "header should contain 'Low'");
        assert!(output.contains("Precip"), "header should contain 'Precip'");
        assert!(output.contains("Wind"), "header should contain 'Wind'");
    }

    #[test]
    fn test_forecast_table_has_separator() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains('─'), "output should contain a separator line");
    }

    #[test]
    fn test_forecast_table_contains_all_dates() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("2026-04-18"), "should contain first date");
        assert!(output.contains("2026-04-19"), "should contain second date");
        assert!(output.contains("2026-04-20"), "should contain third date");
    }

    #[test]
    fn test_forecast_table_contains_descriptions() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("Partly cloudy"), "should contain day 1 description");
        assert!(output.contains("Slight rain"), "should contain day 2 description");
        assert!(output.contains("Overcast"), "should contain day 3 description");
    }

    #[test]
    fn test_forecast_table_contains_temperatures() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("17.4"), "should contain max temp for day 1");
        assert!(output.contains("9.2"), "should contain min temp for day 1");
        assert!(output.contains("°C"), "should contain temperature unit");
    }

    #[test]
    fn test_forecast_table_contains_precipitation() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("4.2"), "should contain precip for day 2");
        assert!(output.contains("mm"), "should contain precipitation unit");
    }

    #[test]
    fn test_forecast_table_contains_wind() {
        let output = format_forecast_table("London", &sample_forecast());
        assert!(output.contains("24.3"), "should contain max wind for day 2");
        assert!(output.contains("km/h"), "should contain wind speed unit");
    }

    #[test]
    fn test_forecast_table_line_count() {
        // location + header + separator + 3 day rows = 6 lines
        let output = format_forecast_table("London", &sample_forecast());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 6, "expected 6 lines: location + header + separator + 3 rows");
    }

    // ── integration with fixtures ─────────────────────────────────────────────

    #[test]
    fn test_format_current_table_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/now_london.json")
            .expect("fixture now_london.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_table("London, England, United Kingdom", &weather);
        assert!(output.contains("London"), "should contain location from fixture");
        assert!(output.contains("15.8"), "should contain temperature from fixture");
        assert!(output.contains("13.7"), "should contain wind speed from fixture");
    }

    #[test]
    fn test_format_forecast_table_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/forecast_london.json")
            .expect("fixture forecast_london.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_table("London, England, United Kingdom", &forecast);
        assert!(output.contains("London"), "should contain location from fixture");
        assert!(output.contains("17.4"), "should contain max temp from fixture");
        assert!(output.contains("2026-04-18"), "should contain date from fixture");
    }

    // ── column_width helper ───────────────────────────────────────────────────

    #[test]
    fn test_column_width_uses_header_when_data_is_shorter() {
        let w = column_width("Description", [3_usize, 5].iter().copied());
        assert_eq!(w, "Description".len());
    }

    #[test]
    fn test_column_width_uses_data_when_longer_than_header() {
        let w = column_width("Hi", [20_usize, 5].iter().copied());
        assert_eq!(w, 20);
    }

    #[test]
    fn test_column_width_empty_data() {
        let w = column_width("Date", std::iter::empty());
        assert_eq!(w, "Date".len());
    }
}

use crate::types::{us_aqi_category, weather_description, AirQualityResponse, CurrentWeatherResponse, ForecastResponse, MarineResponse};

/// Render a title line, a `─` separator, and left-aligned label/value rows.
///
/// `label_width` is computed automatically as `max(label.len())`.  The
/// separator spans `label_width + 2 + max(value.len())` characters so that
/// it always reaches the end of the widest row.
fn render_key_value_table(title: &str, rows: &[(&str, &str)]) -> String {
    let label_width = rows.iter().map(|(lbl, _)| lbl.len()).max().unwrap_or(0);
    let separator_width =
        label_width + 2 + rows.iter().map(|(_, val)| val.len()).max().unwrap_or(0);

    let mut out = format!("{title}\n");
    out.push_str(&"\u{2500}".repeat(separator_width));
    out.push('\n');

    for (label, value) in rows {
        out.push_str(&format!("{label:<label_width$}  {value}\n"));
    }

    out
}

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

    let temperature = format!("{} {}", current.temperature_2m, units.temperature_2m);
    let humidity = format!("{} {}", current.relative_humidity_2m, units.relative_humidity_2m);
    let wind = format!("{} {}", current.wind_speed_10m, units.wind_speed_10m);

    render_key_value_table(
        location,
        &[
            ("Condition", description),
            ("Temperature", &temperature),
            ("Humidity", &humidity),
            ("Wind", &wind),
            ("Time", &current.time),
        ],
    )
}

/// A pre-rendered table column: header text, cell strings, and computed width.
///
/// Produced by [`rendered_col`] and consumed by [`render_data_table`].
/// Using a named struct avoids having to destructure and re-assemble the
/// `(cells, width)` pair that `rendered_col` returns.
struct Column {
    header: String,
    cells: Vec<String>,
    width: usize,
}

/// Render a titled columnar table from pre-rendered columns.
///
/// `title` is printed as the first line.  `columns` is a slice of [`Column`]
/// values as returned by [`rendered_col`].  Columns are separated by two
/// spaces; the last column is never right-padded.  Returns the complete table
/// as a `String`.
fn render_data_table(title: &str, columns: &[Column]) -> String {
    let n = columns.len();
    // separator_total = sum of all widths + 2 chars gap between each pair of columns
    let separator_total: usize = columns.iter().map(|c| c.width).sum::<usize>()
        + if n > 1 { 2 * (n - 1) } else { 0 };

    let row_count = columns.first().map_or(0, |c| c.cells.len());

    let mut out = format!("{title}\n");

    // Header row — all columns padded to their width
    for (i, col) in columns.iter().enumerate() {
        if i > 0 { out.push_str("  "); }
        out.push_str(&format!("{:<w$}", col.header, w = col.width));
    }
    out.push('\n');

    // Separator
    out.push_str(&"\u{2500}".repeat(separator_total));
    out.push('\n');

    // Data rows — all columns padded except the last
    for row in 0..row_count {
        for (i, col) in columns.iter().enumerate() {
            if i > 0 { out.push_str("  "); }
            if i < n - 1 {
                out.push_str(&format!("{:<w$}", col.cells[row], w = col.width));
            } else {
                out.push_str(&col.cells[row]);
            }
        }
        out.push('\n');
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
    render_data_table(location, &[
        rendered_col("Date", daily.time.to_vec()),
        rendered_col("Description",
            daily.weather_code.iter().map(|&c| weather_description(c).to_string()).collect()),
        rendered_col("High",
            daily.temperature_2m_max.iter().map(|t| format!("{t} {}", units.temperature_2m_max)).collect()),
        rendered_col("Low",
            daily.temperature_2m_min.iter().map(|t| format!("{t} {}", units.temperature_2m_min)).collect()),
        rendered_col("Precip",
            daily.precipitation_sum.iter().map(|p| format!("{p} {}", units.precipitation_sum)).collect()),
        rendered_col("Wind",
            daily.wind_speed_10m_max.iter().map(|w| format!("{w} {}", units.wind_speed_10m_max)).collect()),
    ])
}

/// Format hourly marine conditions as a padded columnar table.
///
/// The table has a title line, a header row, and a separator, followed by
/// one row per hour. Column widths are computed from the actual data so
/// values never overflow their column.
///
/// Example output:
/// ```text
/// Marine Conditions — London, England, United Kingdom
/// Time                 Wave Ht  Period   Direction
/// ───────────────────────────────────────────────────
/// 2026-04-18T00:00     1.2 m    6.5 s    240 °
/// ```
pub fn format_marine_table(location: &str, marine: &MarineResponse) -> String {
    let hourly = &marine.hourly;
    let units = &marine.hourly_units;
    render_data_table(&format!("Marine Conditions — {location}"), &[
        rendered_col("Time", hourly.time.to_vec()),
        rendered_col("Wave Ht",
            hourly.wave_height.iter().map(|h| format!("{h:.1} {}", units.wave_height)).collect()),
        rendered_col("Period",
            hourly.wave_period.iter().map(|p| format!("{p:.1} {}", units.wave_period)).collect()),
        rendered_col("Direction",
            hourly.wave_direction.iter().map(|d| format!("{:.0} {}", d, units.wave_direction)).collect()),
    ])
}

/// Format current air quality as an aligned two-column table.
///
/// Each row contains a label on the left and the value on the right,
/// with labels padded to a consistent width so the values line up.
///
/// Example output:
/// ```text
/// Air Quality — London, England, United Kingdom (2026-04-18T18:00)
/// ─────────────────────────────────────
/// PM2.5        8.2 μg/m³
/// PM10         14.7 μg/m³
/// US AQI       35 (Good)
/// European AQI 22
/// ```
pub fn format_air_table(location: &str, air: &AirQualityResponse) -> String {
    let current = &air.current;
    let units = &air.current_units;
    let category = us_aqi_category(current.us_aqi);

    let pm2_5 = format!("{:.1} {}", current.pm2_5, units.pm2_5);
    let pm10 = format!("{:.1} {}", current.pm10, units.pm10);
    let us_aqi = format!("{} ({})", current.us_aqi, category);
    let european_aqi = format!("{}", current.european_aqi);
    let title = format!("Air Quality — {location} ({})", current.time);

    render_key_value_table(
        &title,
        &[
            ("PM2.5", &pm2_5),
            ("PM10", &pm10),
            ("US AQI", &us_aqi),
            ("European AQI", &european_aqi),
        ],
    )
}

/// Pre-render a column and compute its display width in one step.
///
/// Returns a [`Column`] containing the cell values and the column width
/// `max(header.len(), max(cell.len()))`.  Pass the result directly into the
/// `columns` slice of [`render_data_table`] — no destructuring required.
fn rendered_col(header: &str, values: Vec<String>) -> Column {
    let width = values.iter().map(|s| s.len()).fold(header.len(), |acc, n| acc.max(n));
    Column { header: header.to_string(), cells: values, width }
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

    #[test]
    fn test_forecast_table_header_and_separator_same_width() {
        // The header row must be exactly as wide as the separator line so the
        // table is visually square.  Previously the last column header ("Wind")
        // was printed without padding, making the header shorter than the
        // separator whenever wind data like "18.5 km/h" is longer than "Wind".
        let output = format_forecast_table("London", &sample_forecast());
        let lines: Vec<&str> = output.lines().collect();
        // lines[0] = location, lines[1] = header, lines[2] = separator
        let header_len = lines[1].chars().count();
        let separator_len = lines[2].chars().count();
        assert_eq!(
            header_len, separator_len,
            "header row and separator must be the same width; \
             header={header_len}, separator={separator_len}\n\
             header: {}\n\
             sep:    {}",
            lines[1], lines[2],
        );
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
    fn test_format_current_table_imperial_from_fixture() {
        // Verify that format_current_table produces the correct imperial unit
        // strings (°F, mp/h) and values when built from the imperial fixture —
        // closing the gap where format_current_table in the table formatter was
        // only tested against the metric fixture and had no corresponding
        // fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/now_london_imperial.json")
            .expect("fixture now_london_imperial.json");
        let weather: CurrentWeatherResponse = serde_json::from_str(&body).unwrap();
        let output = format_current_table("London, England, United Kingdom", &weather);
        assert!(
            output.contains("London"),
            "table output should contain location from imperial fixture"
        );
        assert!(
            output.contains("60.4"),
            "table output should contain temperature 60.4 from imperial fixture"
        );
        assert!(
            output.contains("\u{b0}F"),
            "table output should contain °F temperature unit from imperial fixture"
        );
        assert!(
            output.contains("8.5"),
            "table output should contain wind speed 8.5 from imperial fixture"
        );
        assert!(
            output.contains("mp/h"),
            "table output should contain mp/h wind unit from imperial fixture"
        );
        assert!(
            output.contains("38"),
            "table output should contain humidity 38 from imperial fixture"
        );
        assert!(
            output.contains("%"),
            "table output should contain % humidity unit from imperial fixture"
        );
        assert!(
            output.contains("Partly cloudy"),
            "table output should contain Partly cloudy description for weather code 2"
        );
        assert!(
            output.contains("2026-04-18T18:00"),
            "table output should contain observation time from imperial fixture"
        );
        assert!(output.contains('\u{2500}'), "table output should contain a separator line");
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

    #[test]
    fn test_format_forecast_table_imperial_from_fixture() {
        // Verify that format_forecast_table emits the correct imperial unit
        // strings (°F, mp/h, inch), correct values (63.3°F max, 48.6°F min,
        // 0.17 inch, 15.1 mp/h), all three dates, and all three weather
        // descriptions when built from the imperial forecast fixture — closing
        // the gap where format_forecast_table was tested against the metric
        // fixture but had no corresponding fixture-backed test for imperial units.
        let body = std::fs::read_to_string("tests/fixtures/forecast_london_imperial.json")
            .expect("fixture forecast_london_imperial.json");
        let forecast: ForecastResponse = serde_json::from_str(&body).unwrap();
        let output = format_forecast_table("London, England, United Kingdom", &forecast);

        assert!(
            output.contains("London"),
            "table output should contain location from imperial fixture"
        );
        assert!(
            output.contains("\u{b0}F"),
            "table output should contain °F as temperature unit from imperial fixture"
        );
        assert!(
            output.contains("mp/h"),
            "table output should contain mp/h as wind speed unit from imperial fixture"
        );
        assert!(
            output.contains("inch"),
            "table output should contain inch as precipitation unit from imperial fixture"
        );
        assert!(
            output.contains("63.3"),
            "table output should contain 63.3 as max temperature for day 1"
        );
        assert!(
            output.contains("48.6"),
            "table output should contain 48.6 as min temperature for day 1"
        );
        assert!(
            output.contains("0.17"),
            "table output should contain 0.17 inch precipitation for day 2"
        );
        assert!(
            output.contains("15.1"),
            "table output should contain 15.1 mp/h wind for day 2"
        );
        assert!(
            output.contains("2026-04-18"),
            "table output should contain first date from imperial fixture"
        );
        assert!(
            output.contains("2026-04-19"),
            "table output should contain second date from imperial fixture"
        );
        assert!(
            output.contains("2026-04-20"),
            "table output should contain third date from imperial fixture"
        );
        assert!(
            output.contains("Partly cloudy"),
            "table output should contain Partly cloudy description for weather code 2"
        );
        assert!(
            output.contains("Slight rain"),
            "table output should contain Slight rain description for weather code 61"
        );
        assert!(
            output.contains("Overcast"),
            "table output should contain Overcast description for weather code 3"
        );
        // header + separator should be the same width
        let lines: Vec<&str> = output.lines().collect();
        // lines[0] = location, lines[1] = header, lines[2] = separator
        let header_len = lines[1].chars().count();
        let separator_len = lines[2].chars().count();
        assert_eq!(
            header_len, separator_len,
            "header and separator must be the same width for imperial forecast table; \
             header={header_len}, separator={separator_len}"
        );
    }

    // ── format_marine_table ────────────────────────────────────────────────────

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
    fn test_marine_table_contains_location() {
        let output = format_marine_table("London, England, United Kingdom", &sample_marine());
        assert!(
            output.contains("London"),
            "output should contain location"
        );
    }

    #[test]
    fn test_marine_table_has_header_row() {
        let output = format_marine_table("London", &sample_marine());
        assert!(output.contains("Time"), "header should contain 'Time'");
        assert!(output.contains("Wave Ht"), "header should contain 'Wave Ht'");
        assert!(output.contains("Period"), "header should contain 'Period'");
        assert!(output.contains("Direction"), "header should contain 'Direction'");
    }

    #[test]
    fn test_marine_table_has_separator() {
        let output = format_marine_table("London", &sample_marine());
        assert!(output.contains('\u{2500}'), "output should contain a separator line");
    }

    #[test]
    fn test_marine_table_contains_wave_values() {
        let output = format_marine_table("London", &sample_marine());
        assert!(output.contains("1.2"), "output should contain wave height 1.2");
        assert!(output.contains("6.5"), "output should contain wave period 6.5");
        assert!(output.contains("240"), "output should contain wave direction 240");
    }

    #[test]
    fn test_marine_table_contains_timestamps() {
        let output = format_marine_table("London", &sample_marine());
        assert!(output.contains("2026-04-18T00:00"), "should contain first timestamp");
        assert!(output.contains("2026-04-18T01:00"), "should contain second timestamp");
    }

    #[test]
    fn test_marine_table_line_count() {
        // title + header + separator + 2 data rows = 5 lines
        let output = format_marine_table("London", &sample_marine());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 5, "expected title + header + separator + 2 data rows");
    }

    #[test]
    fn test_marine_table_header_and_separator_same_width() {
        // The header row must be exactly as wide as the separator line so the
        // table is visually square.  Previously the last column header
        // ("Direction") was printed without padding, which would have caused a
        // mismatch had data values ever exceeded the header width.
        let output = format_marine_table("London", &sample_marine());
        let lines: Vec<&str> = output.lines().collect();
        // lines[0] = title, lines[1] = header, lines[2] = separator
        let header_len = lines[1].chars().count();
        let separator_len = lines[2].chars().count();
        assert_eq!(
            header_len, separator_len,
            "header row and separator must be the same width; \
             header={header_len}, separator={separator_len}\n\
             header: {}\n\
             sep:    {}",
            lines[1], lines[2],
        );
    }

    #[test]
    fn test_marine_table_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/marine_london.json")
            .expect("fixture marine_london.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine_table("London, England, United Kingdom", &marine);
        assert!(output.contains("London"), "should contain location from fixture");
        assert!(output.contains("1.2"), "should contain wave height from fixture");
        assert!(output.contains("2026-04-18T00:00"), "should contain timestamp from fixture");
    }

    #[test]
    fn test_format_marine_table_imperial_from_fixture() {
        // Verify that format_marine_table emits `ft` as the wave height unit,
        // correct imperial values (3.9, 3.6, 3.3 ft), unchanged wave period
        // unit (`s`), all three timestamps, a separator line, and a header row
        // when built from the imperial marine fixture — closing the gap where
        // format_marine_table in the table formatter was tested against the
        // metric fixture but had no corresponding fixture-backed test for
        // imperial units.
        let body = std::fs::read_to_string("tests/fixtures/marine_london_imperial.json")
            .expect("fixture marine_london_imperial.json");
        let marine: MarineResponse = serde_json::from_str(&body).unwrap();
        let output = format_marine_table("London, England, United Kingdom", &marine);

        assert!(output.contains("London"), "should contain location from imperial fixture");
        assert!(
            output.contains(" ft"),
            "table output should contain ft as wave height unit in imperial mode"
        );
        assert!(
            output.contains("3.9"),
            "table output should contain first wave height 3.9 ft"
        );
        assert!(
            output.contains("3.6"),
            "table output should contain second wave height 3.6 ft"
        );
        assert!(
            output.contains("3.3"),
            "table output should contain third wave height 3.3 ft"
        );
        // Wave period unit is unchanged between unit systems
        assert!(
            output.contains(" s"),
            "table output should contain s as wave period unit"
        );
        assert!(
            output.contains("2026-04-18T00:00"),
            "table output should contain first timestamp from imperial fixture"
        );
        assert!(
            output.contains("2026-04-18T01:00"),
            "table output should contain second timestamp from imperial fixture"
        );
        assert!(
            output.contains("2026-04-18T02:00"),
            "table output should contain third timestamp from imperial fixture"
        );
        assert!(output.contains('\u{2500}'), "table output should contain a separator line");
        assert!(output.contains("Wave Ht"), "table output should contain 'Wave Ht' header");
        assert!(output.contains("Period"), "table output should contain 'Period' header");
        assert!(output.contains("Direction"), "table output should contain 'Direction' header");
        // header and separator must be the same width
        let lines: Vec<&str> = output.lines().collect();
        // lines[0] = title, lines[1] = header, lines[2] = separator
        let header_len = lines[1].chars().count();
        let separator_len = lines[2].chars().count();
        assert_eq!(
            header_len, separator_len,
            "header and separator must be the same width for imperial marine table; \
             header={header_len}, separator={separator_len}"
        );
    }

    // ── format_air_table ─────────────────────────────────────────────────────

    fn sample_air() -> AirQualityResponse {
        use crate::types::{AirQualityCurrent, AirQualityUnits};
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
    fn test_air_table_contains_location() {
        let output = format_air_table("London, England, United Kingdom", &sample_air());
        assert!(output.contains("London"), "output should contain location");
    }

    #[test]
    fn test_air_table_contains_pm_values() {
        let output = format_air_table("London", &sample_air());
        assert!(output.contains("8.2"), "output should contain PM2.5 value");
        assert!(output.contains("14.7"), "output should contain PM10 value");
    }

    #[test]
    fn test_air_table_contains_aqi_and_category() {
        let output = format_air_table("London", &sample_air());
        assert!(output.contains("35"), "output should contain US AQI");
        assert!(output.contains("Good"), "output should contain AQI category");
        assert!(output.contains("22"), "output should contain European AQI");
    }

    #[test]
    fn test_air_table_has_separator() {
        let output = format_air_table("London", &sample_air());
        assert!(output.contains('\u{2500}'), "output should contain a separator line");
    }

    #[test]
    fn test_air_table_line_count() {
        // title + separator + 4 data rows = 6 lines
        let output = format_air_table("London", &sample_air());
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 6, "expected title + separator + 4 rows");
    }

    #[test]
    fn test_air_table_from_fixture() {
        let body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: AirQualityResponse = serde_json::from_str(&body).unwrap();
        let output = format_air_table("London, England, United Kingdom", &air);
        assert!(output.contains("London"), "should contain location from fixture");
        assert!(output.contains("8.2"), "should contain PM2.5 from fixture");
        assert!(output.contains("35"), "should contain US AQI from fixture");
    }

    #[test]
    fn test_format_air_table_all_fields_from_fixture() {
        // Verify that format_air_table produces correct values for every field
        // it emits when built from the air fixture — closing the gap where
        // test_air_table_from_fixture only checked location, pm2_5, and us_aqi
        // while leaving pm10 (14.7), european_aqi (22), the measurement
        // timestamp (2026-04-18T18:00), the AQI category ("Good"), the
        // concentration unit (μg/m³), and separator presence unvalidated
        // against real fixture data.
        let geo_body = std::fs::read_to_string("tests/fixtures/geocode_london.json").unwrap();
        let geo: crate::types::GeocodingResponse = serde_json::from_str(&geo_body).unwrap();
        let display_name = geo.results[0].display_name();

        let air_body = std::fs::read_to_string("tests/fixtures/air_london.json")
            .expect("fixture air_london.json");
        let air: AirQualityResponse = serde_json::from_str(&air_body).unwrap();

        let output = format_air_table(&display_name, &air);

        // location — uses geocoded display name
        assert!(
            output.contains("London"),
            "table output should contain location from fixture"
        );

        // measurement timestamp embedded in the title line
        assert!(
            output.contains("2026-04-18T18:00"),
            "table output should contain the measurement timestamp from fixture"
        );

        // PM2.5 value and concentration unit
        assert!(
            output.contains("8.2"),
            "table output should contain PM2.5 value 8.2 from fixture"
        );
        assert!(
            output.contains("\u{03bc}g/m\u{00b3}"),
            "table output should contain concentration unit \u{03bc}g/m\u{00b3} from fixture"
        );

        // PM10 value (this is the field left unchecked by test_air_table_from_fixture)
        assert!(
            output.contains("14.7"),
            "table output should contain PM10 value 14.7 from fixture"
        );

        // US AQI raw integer value
        assert!(
            output.contains("35"),
            "table output should contain US AQI value 35 from fixture"
        );

        // US AQI category string
        assert!(
            output.contains("Good"),
            "table output should contain AQI category 'Good' for AQI 35 from fixture"
        );

        // European AQI value (also left unchecked by test_air_table_from_fixture)
        assert!(
            output.contains("22"),
            "table output should contain European AQI value 22 from fixture"
        );

        // separator line
        assert!(
            output.contains('\u{2500}'),
            "table output should contain a separator line"
        );

        // line count: title + separator + 4 data rows = 6 lines
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(
            lines.len(),
            6,
            "expected title + separator + 4 data rows = 6 lines, got: {}",
            lines.len()
        );
    }

    // ── render_key_value_table helper ─────────────────────────────────────────

    #[test]
    fn test_render_key_value_table_contains_title() {
        let out = render_key_value_table("My Title", &[("Key", "Value")]);
        assert!(out.starts_with("My Title\n"), "first line should be the title");
    }

    #[test]
    fn test_render_key_value_table_has_separator() {
        let out = render_key_value_table("Title", &[("Key", "Value")]);
        assert!(out.contains('\u{2500}'), "output should contain a separator line");
    }

    #[test]
    fn test_render_key_value_table_aligns_values() {
        // "Short" (5 chars) is padded to 11 chars (width of "LongerLabel"),
        // so the two-space gap starts at position 11 and the value at 13.
        let out = render_key_value_table(
            "Title",
            &[("Short", "value_a"), ("LongerLabel", "value_b")],
        );
        let lines: Vec<&str> = out.lines().collect();
        // line 0 = title, line 1 = separator, lines 2+ = data
        // The longest label is "LongerLabel" (11 chars); verify the
        // character at index 11 in each data line is the first space of
        // the two-space gap (labels are left-padded to label_width).
        let label_width = "LongerLabel".len();
        for data_line in &lines[2..] {
            let ch = data_line.chars().nth(label_width).unwrap_or('X');
            assert_eq!(
                ch, ' ',
                "char at label_width should be a gap space in {data_line:?}"
            );
        }
    }

    #[test]
    fn test_render_key_value_table_line_count() {
        // title + separator + N data rows
        let out = render_key_value_table("Title", &[("A", "1"), ("B", "2"), ("C", "3")]);
        assert_eq!(out.lines().count(), 5, "expected title + separator + 3 rows");
    }

    // ── rendered_col helper ───────────────────────────────────────────────────

    #[test]
    fn test_rendered_col_returns_values_and_header_width_when_data_is_shorter() {
        let values = vec!["a".to_string(), "bb".to_string()];
        let col = rendered_col("LongHeader", values.clone());
        assert_eq!(col.cells, values);
        assert_eq!(col.width, "LongHeader".len());
        assert_eq!(col.header, "LongHeader");
    }

    #[test]
    fn test_rendered_col_returns_data_width_when_data_is_longer() {
        let long = "a_very_long_value".to_string();
        let expected_len = long.len();
        let col = rendered_col("Hi", vec![long.clone()]);
        assert_eq!(col.cells, vec![long]);
        assert_eq!(col.width, expected_len);
    }

    #[test]
    fn test_rendered_col_empty_values_uses_header_width() {
        let col = rendered_col("Date", vec![]);
        assert!(col.cells.is_empty());
        assert_eq!(col.width, "Date".len());
    }

    // ── render_data_table helper ──────────────────────────────────────────────

    #[test]
    fn test_render_data_table_title_is_first_line() {
        let out = render_data_table("My Title", &[
            rendered_col("A", vec!["r1".to_string()]),
            rendered_col("B", vec!["val".to_string()]),
        ]);
        assert!(out.starts_with("My Title\n"), "first line should be the title");
    }

    #[test]
    fn test_render_data_table_header_and_separator_same_width() {
        // The header row must have the same character width as the separator so
        // the table looks square regardless of data values.
        let out = render_data_table("Title", &[
            rendered_col("A", vec!["short".to_string()]),
            rendered_col("B", vec!["a_longer_value".to_string()]),
        ]);
        let lines: Vec<&str> = out.lines().collect();
        // lines[0] = title, lines[1] = header, lines[2] = separator
        let header_len = lines[1].chars().count();
        let separator_len = lines[2].chars().count();
        assert_eq!(
            header_len, separator_len,
            "header and separator must be the same width; header={header_len}, separator={separator_len}"
        );
    }

    #[test]
    fn test_render_data_table_last_column_not_padded() {
        // The last column cell should not be followed by trailing spaces.
        // "LongHeader" is wider than the single cell value "x", so the last
        // column width is driven by the header.  The data row must end with
        // "x" — not with trailing spaces — because the last column is never
        // right-padded.
        let out = render_data_table("Title", &[
            rendered_col("A", vec!["abc".to_string()]),
            rendered_col("LongHeader", vec!["x".to_string()]),
        ]);
        let lines: Vec<&str> = out.lines().collect();
        // lines[3] is the data row; it must end with the cell value, not spaces
        let data_line = lines[3];
        assert!(
            data_line.ends_with('x'),
            "last column should not be right-padded; data row = {data_line:?}"
        );
    }

    #[test]
    fn test_render_data_table_line_count() {
        // title + header + separator + N data rows
        let out = render_data_table("Title", &[
            rendered_col("Col", vec!["v1".to_string(), "v2".to_string()]),
        ]);
        assert_eq!(out.lines().count(), 5, "expected title + header + separator + 2 data rows");
    }
}

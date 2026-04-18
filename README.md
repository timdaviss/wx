# wx — a friendly weather CLI

wx gives you weather at a glance.

```
wx now london
wx forecast tokyo --days 5
wx history berlin --from 2024-01-01 --to 2024-01-31
wx air "new york" --format json
wx marine miami --format csv
```

Supports current conditions, forecasts, historical data, air quality,
and marine conditions via the [Open-Meteo API](https://open-meteo.com/).
No API key required.

## Install

```
cargo install --path .
```

## Usage

```
wx <command> <location> [options]
```

### Commands

| Command    | Description              | Status |
|------------|--------------------------|--------|
| `now`      | Current conditions       | ✅     |
| `forecast` | Multi-day forecast       | stub   |
| `history`  | Historical data          | stub   |
| `air`      | Air quality              | —      |
| `marine`   | Marine conditions        | —      |

### Options

| Option            | Description                | Status |
|-------------------|----------------------------|--------|
| `--format text`   | Human-readable (default)   | ✅     |
| `--format json`   | Raw JSON output            | stub   |
| `--format csv`    | CSV output                 | —      |
| `--format table`  | Table output               | —      |
| `--units metric`  | Metric units (default)     | ✅     |
| `--units imperial`| Imperial units             | —      |

## Status

Early. `wx now` works. Everything else is aspirational — for now.

## API

All data comes from [Open-Meteo](https://open-meteo.com/). No API key
needed. Please respect their fair-use policy: avoid excessive requests,
cache where possible, and don't hit the API during tests.

## License

MIT

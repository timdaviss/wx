//! # wx — a friendly weather CLI library
//!
//! This crate provides the core types, HTTP client abstraction, geocoding
//! helper, command implementations, and output formatters for the `wx`
//! command-line tool.  Every command is powered by the
//! [Open-Meteo](https://open-meteo.com/) family of APIs, which are free
//! and require no API key.
//!
//! ## Public modules
//!
//! | Module | Purpose |
//! |--------|---------|
//! | [`cli`] | Clap argument structs and enums (`OutputFormat`, `Units`, …) |
//! | [`client`] | [`client::HttpClient`] trait + [`client::LiveHttpClient`] + `MockHttpClient` |
//! | [`commands`] | One sub-module per subcommand (`now`, `forecast`, `history`, `air`, `marine`) |
//! | [`format`] | Output formatters for text, JSON, CSV, and table layouts |
//! | [`geocode`] | Resolve a place-name string to (display_name, lat, lon) |
//! | [`types`] | Shared data types and helpers (`weather_description`, `us_aqi_category`, …) |
//!
//! ## Architecture
//!
//! ```text
//! main.rs
//!   └── parses CLI args with clap (cli.rs)
//!         └── dispatches to commands/<name>.rs::run(client, args)
//!               ├── geocodes the location (geocode.rs)
//!               ├── fetches data via HttpClient (client.rs)
//!               ├── deserializes into types (types.rs)
//!               └── renders output via format/ (format/mod.rs)
//! ```
//!
//! ## Testing
//!
//! All tests are offline and deterministic.  The `MockHttpClient` in
//! [`client`] returns fixture data from `tests/fixtures/` based on URL
//! substring matching, so no real network calls are ever made during
//! `cargo test`.

pub mod cli;
pub mod client;
pub mod commands;
pub mod format;
pub mod geocode;
pub mod types;

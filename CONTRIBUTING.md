# Contributing to wx

## Adding a new command

1. Create `src/commands/<name>.rs`. Follow the pattern in `src/commands/now.rs`.
2. The command function signature should be:
   ```rust
   pub fn run(client: &dyn HttpClient, args: &<Name>Args) -> Result<()>
   ```
3. Add the subcommand variant to `Command` in `src/cli.rs`.
4. Wire it up in `main.rs`.
5. Add fixtures in `tests/fixtures/` — recorded responses from the real API.
6. Add integration tests in `tests/integration.rs`.

## Adding a new output format

1. Add a module in `src/format/`.
2. Implement formatting for each weather type that supports it.
3. The `--format` flag is defined in `src/cli.rs` as `OutputFormat`.

## Conventions

- **No API calls in tests.** All tests use `MockHttpClient` backed by fixtures.
  Open-Meteo is free but has quotas. Tests must be deterministic and offline.
- **No `unwrap()` or `expect()` in library code.** Use `?` and proper error types.
- **Small functions.** If a function is over 40 lines, it probably wants splitting.
- **Explicit error types** via `thiserror` for library errors. `anyhow` is fine in `main.rs`.
- **Every new command gets at least one fixture and one integration test.**
- **Run `cargo clippy -- -D warnings` before committing.** CI enforces this.

## Recording fixtures

To record a new fixture from the real API:

```bash
curl "https://api.open-meteo.com/v1/forecast?latitude=51.5085&longitude=-0.1257&current=temperature_2m,weather_code,wind_speed_10m,relative_humidity_2m" \
  | python3 -m json.tool > tests/fixtures/now_london.json
```

Always record from the real API, never fabricate fixture JSON by hand.
This ensures the fixture shape matches what the code will actually receive.

## Project structure

```
src/
  main.rs          — entry point, wires CLI to commands
  lib.rs           — public API re-exports
  cli.rs           — clap definitions
  client.rs        — HttpClient trait + implementations
  types.rs         — shared data types
  commands/        — one module per subcommand
  format/          — output formatters
tests/
  integration.rs   — end-to-end CLI tests using fixtures
  fixtures/        — recorded API responses
```

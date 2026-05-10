# Changelog

All notable changes to this crate are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] — 2026-05-10

Initial release.

### Added

- Asynchronous `Client` (default) and synchronous `BlockingClient` (behind the
  `blocking` feature), both built through a single `ClientBuilder`.
- Coverage of the documented OpenCellID API endpoints:
  - `cell/get` — `Client::get_cell`
  - `cell/getInArea` — `Client::get_cells_in_area` (CSV, behind the `csv` feature)
  - `cell/getInAreaSize` — `Client::get_cells_in_area_size`
  - `measure/add` — `Client::add_measurement`
  - `measure/uploadCsv` — `Client::upload_csv`
  - `measure/uploadJson` — `Client::upload_json`
  - `measure/uploadClf` — `Client::upload_clf`
- Typed domain model: `Bbox`, `Cell`, `CellCount`, `CellKey`, `Measurement`,
  `MeasurementsPayload`, `Radio`, `AreaQuery`, `GetCellsInAreaParams`.
- Opaque error wrappers: `Error`, `TransportError`, `UrlError`, `ParseError`,
  `ApiErrorCode` — `reqwest::Error`, `url::ParseError`, `serde_json::Error`,
  `csv::Error`, and `std::io::Error` are not exposed in the public surface.
- `tracing` spans on every public call; URLs in `debug` logs have their `key=`
  query parameter redacted.
- Length-bounded server response reads (`MAX_RESPONSE_BYTES = 8 MiB`) and
  upload bodies (`MAX_UPLOAD_BYTES = 2 MiB`).
- TLS backend selection through `rustls-tls` (default) or `native-tls`.
- 50 unit tests, 10 wiremock-based integration tests, 6 doctests.
- Property-based tests (`proptest`) for `Bbox` invariants.
- Examples: `examples/get_cell.rs`, `examples/get_cell_blocking.rs`.

[Unreleased]: https://github.com/johnlepikhin/opencellid/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/johnlepikhin/opencellid/releases/tag/v0.1.0

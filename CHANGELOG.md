# Changelog

All notable changes to this crate are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and
this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] — 2026-05-10

### Added

- CSV-dump downloads from `/ocid/downloads`:
  - `Client::download_dump` / `BlockingClient::download_dump` — stream the
    gzipped dump to any `AsyncWrite` / `Write`.
  - `Client::download_dump_to_path` / `BlockingClient::download_dump_to_path`
    — atomic write through a `*.part` sidecar (with cleanup-on-error logged
    at `warn`).
  - `Client::list_daily_diffs` / `BlockingClient::list_daily_diffs` —
    enumerate daily-differential dumps advertised on `/downloads.php`.
- Public types: `DumpKind` (`World`, `Country(Mcc)`, `Daily { date_utc }`),
  `DumpRow`, `DumpListing`. All `#[non_exhaustive]`.
- `DumpKind::daily(&str) -> Result<Self>` — validating constructor.
- `parse_dump_csv<R: Read>` — iterator over `DumpRow` (under `csv` feature),
  with `# Examples` doctest.
- `ClientBuilder::download_timeout` — separate per-request timeout for
  downloads (default 1 hour). The regular `timeout` (30 s default) was too
  short for streaming the world export.
- `ClientBuilder::max_dump_bytes` — override the 5 GiB defensive ceiling.
- Tracing redaction now also covers the `token` query parameter (used by the
  download endpoints), in addition to `key`. Dump spans now include `kind`
  (`world | mcc | diff`) and a recorded `bytes` count on success.
- Example: `examples/download_dump.rs`.

### Changed

- Async `tokio` dependency now also enables the `fs` and `io-util` features
  (needed for `download_dump_to_path` and `AsyncWriteExt`).
- `DumpRow` is now gated on the `csv` feature (the type is only useful with
  the parser).
- `DumpRow` field names align with the rest of the crate via serde aliasing:
  `mnc` (← `net`), `lac` (← `area`), `cell_id` (← `cell`).
- `DumpRow.unit` is now `Option<u16>` instead of `Option<i32>` to match
  `Measurement.psc/pci`.
- `DumpKind::Country(mcc)` validates that `mcc ∈ 200..=999` (ITU range).
- `download_dump` and friends now share `validate_dump_head` between the
  async and blocking clients.

### Notes

- OpenCellID enforces **two downloads per file per token per day**. The
  library does not retry on `RATE_LIMITED`; the caller decides.
- Dumps are streamed gzipped on the wire — decompress with `flate2`,
  `gunzip`, or similar before piping the bytes through `parse_dump_csv`.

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

[Unreleased]: https://github.com/johnlepikhin/opencellid/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/johnlepikhin/opencellid/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/johnlepikhin/opencellid/releases/tag/v0.1.0

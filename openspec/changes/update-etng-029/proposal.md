# Proposal

## Why

etng 0.29.0 читает `GPSAltitude`/`GPSAltitudeRef` из MTS MDPM. ftng был
запинен на 0.28.2, поэтому `gettags` для MTS всё ещё показывал altitude NIL.

## What Changes

- `etng-core` tag `v0.28.2` → `v0.29.0`.
- `ftng gettags` на MTS печатает `GPSAltitude` и `GPSAltitudeRef`.
- Новых ftng-полей нет; это использование исправления backend.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: MTS altitude.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`, tests/docs.

# Proposal

## Why

etng 0.30.0 сохраняет многозначные IPTC/XMP-теги как `Value::Array`.
ftng был запинен на 0.29.0 и не мог использовать массивы; `gettags` обязан
отличать array от scalar.

## What Changes

- `etng-core` tag `v0.29.0` → `v0.30.0`.
- `gettags` печатает `(Array)` для многозначных `Keywords`, `By-line`,
  `Creator`, `Subject`; значения — через `, `.
- Scalar-теги остаются как были.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: array-класс.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`, `ops/gettags.rs`, tests.

# Proposal

## Why

etng 0.31.0 сам выдаёт отдельные MOV GPS-теги. ftng больше не должен
разбирать `GPSCoordinates` вручную; fallback скрывал бы баги парсера etng и
дублировал логику.

## What Changes

- `etng-core` tag → v0.31.0.
- Удалён `derived_gps` fallback; `gettags` берёт `GPS:*` напрямую.
- Тест обновлён на нативные теги.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: MOV GPS без fallback.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`, `ops/gettags.rs`.

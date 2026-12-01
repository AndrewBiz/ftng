# Proposal

## Why

etng 0.37.0 завершает нативное чтение Canon CR3: CanonCustom, FocusDistance,
DOF/Lens и предупреждения для усечённого `mdat`. ftng должен получать эти
данные через `etng-core`, а не через exiftool-fallback.

## What Changes

- `etng-core` tag → `v0.37.0`.
- `gettags --full_dump` показывает новые нативные CR3-теги.
- Релиз ftng 0.10.0.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: нативные Canon CR3-теги доступны без fallback.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`.
- Тесты/gettags на `canon-r6.cr3`.
- README/CHANGELOG версии 0.10.0.

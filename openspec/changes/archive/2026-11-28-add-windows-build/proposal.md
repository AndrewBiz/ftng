# Proposal

## Why

Пользователям Windows нужен готовый `ftng.exe`, а `etng-core` до 0.28.2 не
собирался под Windows из-за Unix-only системных полей. Добавляем
кросс-сборку `x86_64-pc-windows-gnu` и Windows-артефакт релиза.

## What Changes

- `etng-core` обновлён до `v0.28.2` (Windows system fields).
- Release-процесс собирает `ftng-<version>-x86_64-pc-windows-gnu.zip` с
  `ftng.exe`, README и LICENSE.
- README получает Windows-инструкцию.
- Linux/macOS-поведение не меняется.

## Capabilities

### New Capabilities

- `ftng-windows-build`: сборка и поставка Windows x64.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`
- README/CHANGELOG
- release assets; CI остаётся Linux-only.

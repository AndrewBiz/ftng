# Proposal

## Why

`gettags` — последняя заглушка ftng. Нужен просмотр тегов в phtools-стиле:
выбранные группы для быстрой проверки и `--full_dump` для всех полей.

## What Changes

- `ftng gettags` читает stdin и печатает phtools-группы тегов.
- `--full_dump` (alias `--full-dump`) печатает системные поля и все теги.
- Sink: stdout — отчёт; ошибки файлов в stderr, exit 1.
- Классы значений: `DateTime`, `String`, `Integer`, `Float`, `Rational`.

## Capabilities

### New Capabilities

- `ftng-gettags`: отчёт по тегам файла.

## Impact

- `crates/ftng-core/src/ops/gettags.rs`
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

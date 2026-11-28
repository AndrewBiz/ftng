# Proposal

## Why

`ls` — первая рабочая команда ftng и источник для остальных pipeline-команд.
Нужен phtools-совместимый список файлов с фильтрацией по типам, маскам,
рекурсии и диапазону имён.

## What Changes

- Реализовать `ftng ls` и `ftng_core::ops::ls`.
- Поддержать `-R`, `--range`, `--supported-types`.
- Классифицировать поддерживаемые image/raw/video/audio расширения; CR2 —
  осознанное расширение phtools-набора.
- Сортировать case-insensitive, пропускать hidden и unsupported, убирать
  дубликаты.
- Печатать пути в stdout; broken pipe завершать успешно.

## Capabilities

### New Capabilities

- `ftng-ls`: листинг поддерживаемых медиафайлов.

## Impact

- `crates/ftng-core/src/contract/media_type.rs`
- `crates/ftng-core/src/ops/ls.rs`
- `crates/ftng-cli/src/main.rs`
- README/docs contract.

# Proposal

## Why

`rename` — основная операция ftng: привести камерные имена к стандарту
`YYYYmmdd-HHMMSS_AAA ORIGINAL.EXT`, сохранив дату из метаданных или уже
стандартного имени.

## What Changes

- `ftng rename -a NICK [FILE...]` и pipe-режим через stdin.
- Приоритет дат из `date-source` контракта (EXIF/IPTC/XMP/Apple/QuickTime/
  FileModifyDate).
- Для стандартного имени сохранять дату и original, меняя только автора.
- `--dry-run`, `--force`, collision detection.
- stdout — итоговые пути, stderr — источник даты; exit 1 при ошибках файлов.
- Без внешнего exiftool: `read_metadata` использует `FallbackMode::Never`.

## Capabilities

### New Capabilities

- `ftng-rename-basic`: базовое переименование в стандартное имя.

## Impact

- `crates/ftng-core/src/contract/dates.rs`
- `crates/ftng-core/src/ops/rename.rs`
- `crates/ftng-cli/src/main.rs`
- README/docs contract.

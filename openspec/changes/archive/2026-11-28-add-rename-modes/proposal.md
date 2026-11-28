# Proposal

## Why

Базовый `rename` умеет только стандартное имя и смену автора. phtools
использует `rename` ещё для очистки, сдвига даты, ручной даты и
принудительного тега; без этих режимов нельзя заменить `phrename`.

## What Changes

- `--clean [-H HEADER]` — вернуть original, срезать header.
- `--shift-time SECONDS` — сдвинуть дату в стандартном имени; нестандартное
  имя — ошибка.
- `--manual-date YYYYmmdd-HHMMSS -a NICK [-H HEADER] [-s SECONDS]` —
  ручная дата для нестандартных имён; стандартное имя не трогать и не
  двигать manual-часы.
- `-t/--tag TAG` — принудительный источник даты.
- Валидация несовместимых режимов и `--dry-run` для всех режимов.

## Capabilities

### New Capabilities

- `ftng-rename-modes`: clean, shift-time, manual-date и forced tag.

## Impact

- `crates/ftng-core/src/contract/dates.rs` (`resolve_tag`)
- `crates/ftng-core/src/ops/rename.rs` (`RenameMode`)
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

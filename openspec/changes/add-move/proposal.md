# Proposal

## Why

`ls | rename` уже работает, но раскладка архива упирается в `move`-заглушку.
Нужен pipe-friendly `move` с phtools-совместимым `--arrange`, безопасной
политикой коллизий и корректным переносом между файловыми системами
(SD-карта → диск).

## What Changes

- `ftng move [TARGET_FOLDER]` читает пути из stdin; target по умолчанию `.`.
- `-a/--arrange`: обычные изображения и аудио — в корень, RAW — в `RAW/`,
  видео — в `VIDEO/`; каталоги создаются, пустые удаляются после.
- `--dry-run`, `--force`.
- Target обязан существовать; RAW/VIDEO создаются только с `--arrange`.
- При `EXDEV` — copy + удаление источника с сохранением mtime.
- Ошибки отдельных файлов не останавливают batch; exit 1 в конце.

## Capabilities

### New Capabilities

- `ftng-move`: перенос и раскладка медиафайлов.

## Impact

- `crates/ftng-core/src/ops/move.rs`
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

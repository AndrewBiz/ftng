# Proposal

## Why

`backup` — вторая операция после раскладки: перед изменениями нужно сохранить
копию исходников. phtools `phbackup` копирует в `backup/` с сохранением
атрибутов и пропускает пути дальше по pipe.

## What Changes

- `ftng backup [-b DIR]` читает пути из stdin, по умолчанию `./backup`.
- Создаёт каталог (включая родителей), копирует файлы, сохраняет mtime/atime.
- stdout — исходные пути без изменений (filter).
- `--dry-run`, `--force`; существующий backup-файл без `--force` — ошибка.
- Ошибки отдельных файлов не останавливают batch; exit 1 в конце.

## Capabilities

### New Capabilities

- `ftng-backup`: резервное копирование медиафайлов.

## Impact

- `crates/ftng-core/src/ops/backup.rs`
- `crates/ftng-core/src/ops/file_copy.rs`
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

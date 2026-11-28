# Proposal

## Why

Перед реальным архивом нужны проверки на путях с пробелами/юникодом,
длинных именах, одинаковых basename и временных файлах. Найдены два реальных
дефекта: `stdin` обрезал пробелы по краям пути, а temp-файлы move/backup
добавляли суффикс к полному имени и могли превысить лимит 255 байт.

## What Changes

- `read_stdin_paths` и rename stdin больше не делают `trim()`; срезается
  только `\r`.
- temp-файлы move/backup получают короткое имя `.ftng-tmp-<pid>-<n>`.
- Тесты: leading-space путь, Unicode, длинное имя, duplicate basename.
- Проверка Windows path/case через CI.

## Capabilities

### New Capabilities

- `ftng-hardening`: устойчивость file-ops к реальным путям.

## Impact

- `crates/ftng-cli/src/main.rs`
- `crates/ftng-core/src/ops/{move,backup}.rs`
- CLI tests.

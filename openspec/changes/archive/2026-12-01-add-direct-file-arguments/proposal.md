# Proposal

## Why

Сейчас большинство подкоманд ftng принимают пути только из stdin: чтобы обработать один файл, нужен отдельный `ls` или пайп. Для точечной обработки и запуска через `parallel`/`xargs` удобнее передать имя файла прямо в аргументах. Кроме того, у `move` target задаётся первым позиционным аргументом, что мешает однозначно добавить файлы в аргументы.

## What Changes

- `rename` уже принимает `FILE...`; поведение сохраняется и становится общим правилом.
- `gettags`, `fixdto`, `fixfmd`, `backup` получают позиционный `FILE...`.
- `move` получает позиционный `FILE...`, а target теперь задаётся только через `-t/--target TARGET_FOLDER` (**BREAKING** для старого `ftng move TARGET`).
- Общее правило: если передан хотя бы один файл, stdin не читается; без файлов команда читает stdin, как раньше.
- `ls` не меняется: он уже принимает пути/маски аргументами.
- Обновляются help-тексты, `docs/contract.md` и тесты CLI.

## Capabilities

### New Capabilities

- `ftng-cli-input`: единое правило прямого задания файлов аргументами и приоритета над stdin.

### Modified Capabilities

- `ftng-move`: target переносится в `-t/--target`, позиционные аргументы становятся файлами; stdin остаётся fallback без файлов.

## Impact

- `crates/ftng-cli/src/main.rs`: `clap`-структуры аргументов, общий resolver путей.
- `crates/ftng-cli/tests/cli.rs`: сценарии direct vs stdin, включая breaking-синтаксис `move`.
- `docs/contract.md`, `CHANGELOG.md`.
- Скрипты, использующие `ftng move TARGET` как позиционный target, должны перейти на `ftng move -t TARGET`.

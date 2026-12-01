# Tasks

## 1. Общий resolver и CLI-аргументы

- [x] 1.1 Добавить `read_paths(files, operation)` и перевести `rename` на него; `cargo test --workspace` проходит.
- [x] 1.2 Добавить позиционные `FILE...` в `GettagsArgs`, `FixdtoArgs`, `FixfmdArgs`, `BackupArgs`; `cargo check -p ftng-cli` проходит.
- [x] 1.3 Переделать `MoveArgs`: `files` позиционные, target только `-t/--target`; обновить help-тексты и `run_move`; `cargo check -p ftng-cli` проходит.
- [x] 1.4 Перевести `run_gettags`, `run_fixdto`, `run_fixfmd`, `run_backup`, `run_move` на `read_paths`; `cargo fmt --all -- --check` проходит.

## 2. Тесты прямого ввода

- [x] 2.1 Добавить CLI-тесты direct-аргументов для `gettags`, `fixdto`, `fixfmd`, `backup`; `cargo test --workspace` проходит.
- [x] 2.2 Добавить тест приоритета аргументов над stdin (поданный pipe игнорируется) и `move -t target file`; `cargo test --workspace` проходит.
- [x] 2.3 Проверить, что `rename` с файлом и pipe по-прежнему обрабатывает только аргумент; `cargo test --workspace` проходит.

## 3. Документация и интеграция

- [x] 3.1 Обновить `docs/contract.md` и `CHANGELOG.md` (breaking `move -t`, direct FILE); `cargo fmt --all -- --check` проходит.
- [x] 3.2 Прогнать `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --locked`; проверить `openspec validate add-direct-file-arguments --strict`.

## Workflow follow-up

- Создать PR `change/add-direct-file-arguments`, дождаться зелёного CI.
- Смержить с `--no-ff`, запушить в `github` и `gitverse`.
- После архивации посчитать стоимость change-а и закоммитить `stats-report.md` отдельно.

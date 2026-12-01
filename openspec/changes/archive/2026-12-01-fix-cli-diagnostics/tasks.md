# Tasks

## 1. Каноническое имя подкоманды

- [x] 1.1 Добавить `Command::name() -> &'static str` и использовать его в `main()` для верхнеуровневого префикса; проверить, что все семь команд возвращают имя clap-подкоманды.
- [x] 1.2 Заменить runtime-префиксы в `run_rename`, `run_move`, `run_backup`, `run_fixdto`, `run_fixfmd` и `run_gettags` на локальные `const COMMAND`; `cargo fmt --all -- --check` проходит.
- [x] 1.3 Убрать дублирование имени команды из `bail!`/`read_stdin_paths`, чтобы итоговый stderr не содержал `ftng gettags: gettags ...`; проверить `cargo build`.

## 2. Проверки диагностики

- [x] 2.1 Добавить CLI-тесты, которые для каждой подкоманды вызывают runtime-ошибку и проверяют префикс `ftng <command>:` в stderr; `cargo test --workspace` проходит.
- [x] 2.2 Добавить тест argv0-алиаса (`phrename`) на канонический префикс `ftng rename:`; `cargo test --workspace` проходит.

## 3. Интеграция и документация

- [x] 3.1 Проверить, что stdout, exit codes и broken-pipe поведение не изменились; `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` проходят.
- [x] 3.2 Зафиксировать изменение текста stderr в `CHANGELOG.md` для следующего релиза и проверить, что `cargo fmt --all -- --check` и `cargo build --locked` проходят.

## Workflow follow-up

- Создать PR `change/fix-cli-diagnostics`, дождаться зелёного CI.
- Смержить с `--no-ff`, запушить в `github` и `gitverse`.
- После архивации посчитать стоимость change-а и закоммитить `stats-report.md` отдельно.

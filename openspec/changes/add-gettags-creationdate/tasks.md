# Tasks

## 1. Реализация тега

- [x] 1.1 Добавить `CreationDate` в группу `CreateDate` и в `is_date_tag`; `cargo check -p ftng-core` проходит.
- [x] 1.2 Добавить unit-тест на присутствие значения и `NIL`, а также на неизменность full dump; `cargo test --workspace` проходит.
- [x] 1.3 Обновить `docs/contract.md` и `CHANGELOG.md`; `cargo fmt --all -- --check` проходит.

## 2. Интеграция

- [x] 2.1 Прогнать `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --locked`; `openspec validate add-gettags-creationdate --strict` проходит.
- [x] 2.2 Проверить вывод на реальном MOV из корпуса: строка `CreationDate` в группе `CreateDate`, без `ftng:`-ошибок в stderr.

## Workflow follow-up

- Создать PR `change/add-gettags-creationdate`, дождаться зелёного CI.
- Смержить с `--no-ff`, запушить в `github` и `gitverse`.
- После архивации посчитать стоимость change-а и закоммитить `stats-report.md` отдельно.

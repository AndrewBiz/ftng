# Proposal

## Why

До реализации `ls` и `rename` нужен единый, тестируемый контракт имени.
Иначе парсинг расползётся по командам и повторит разные правила phtools и
ftools-rs.

## What Changes

- Добавить `ftng_core::contract::ParsedName`.
- Поддержать canonical `YYYYmmdd-HHMMSS_AAA ORIGINAL` и legacy-формы phtools:
  короткое время, дата без времени, год, `[ID]`, `{FLAGS}`.
- Author 3–6 ASCII, нормализация в uppercase.
- Форматирование canonical-имени с сохранением `[ID]`/`{FLAGS}`.
- Golden/unit-тесты на валидные и невалидные имена.

## Capabilities

### New Capabilities

- `ftng-name-contract`: разбор и форматирование имени, author, legacy-формы.

## Impact

- `crates/ftng-core/src/contract/{name.rs,author.rs,mod.rs}`.
- Зависимости `chrono`, `regex`.

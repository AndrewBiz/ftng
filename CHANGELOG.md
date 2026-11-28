# Changelog

## 0.2.0 — 2026-11-28

### Добавлено

- `rename --clean` с `--header`, `--shift-time`, `--manual-date` и шагом
  `--shift-time`, принудительный `--tag`.
- Manual-режим сохраняет уже стандартное имя и не двигает manual-часы.
- CLI-тесты clean/shift/manual и unit-тесты forced tag.

## 0.1.0 — 2026-11-28

### Добавлено

- Rust workspace `ftng` с `ftng-core` и `ftng-cli`.
- Контракт имён: canonical + legacy phtools, author 3–6, `[ID]`/`{FLAGS}`.
- `ftng ls`: маски, `-R`, `--range`, `--supported-types`, CR2.
- `ftng rename`: базовое переименование, приоритет дат, `--dry-run`,
  collision detection, Apple `Keys:CreationDate`.
- CI без Ruby/Cucumber/exiftool.

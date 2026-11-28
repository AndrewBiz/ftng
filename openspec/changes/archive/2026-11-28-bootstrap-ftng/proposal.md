# Proposal

## Why

`phtools` работает, но требует Ruby, Cucumber, MiniExiftool и внешний
exiftool; `ftools-rs` остановился на двух командах и хрупком чтении JPG.
Нужен новый Rust-проект `ftng`, который сохраняет pipe-контракт phtools,
но использует `etng-core` как metadata-движок и развивается через OpenSpec.

## What Changes

- Создать workspace `ftng` с `ftng-core` и `ftng-cli`.
- Подключить `etng-core` как единственный metadata backend.
- Зафиксировать контракт имени, приоритет дат, типы файлов и поведение
  команд в `docs/contract.md`.
- Задать CLI-каркас `ftng` с командами `ls`, `rename`, `move`, `backup`,
  `fixdto`, `fixfmd`, `gettags`; в bootstrap они только объявлены.
- Настроить CI без Ruby/Cucumber/exiftool.
- Дальнейшие изменения — только отдельными OpenSpec change.

## Capabilities

### New Capabilities

- `ftng-bootstrap`: собираемый Rust-каркас, CLI version/help, документация
  контракта и CI-гейты.

### Modified Capabilities

Нет.

## Impact

- Новый репозиторий `AndrewBiz/ftng` (GitHub) и `kazimir_bizik/ftng`
  (GitVerse).
- Зависимость от `etng-core` tag `v0.28.1`.
- Runtime не требует Ruby, Cucumber или exiftool.

## Out of Scope

- Реализация файловых операций — отдельные change.
- `phevent`, `phtagset`, MTS date write.

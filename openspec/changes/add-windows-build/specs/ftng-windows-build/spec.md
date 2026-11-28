# ftng-windows-build Specification

## Purpose

Сборка и поставка `ftng` для Windows x64.

## ADDED Requirements

### Requirement: Windows build

Проект SHALL собираться под `x86_64-pc-windows-gnu` без Unix-only API.

#### Scenario: Cross-build
- **WHEN** выполняется `cargo build --release --target x86_64-pc-windows-gnu`
- **THEN** создаётся `ftng.exe` формата PE32+ x86-64

### Requirement: Windows asset

Релиз SHALL содержать ZIP с `ftng.exe`, README и LICENSE и `.sha256`.

#### Scenario: Download
- **WHEN** пользователь скачивает Windows ZIP
- **THEN** после распаковки `ftng.exe --version` работает на Windows 10+

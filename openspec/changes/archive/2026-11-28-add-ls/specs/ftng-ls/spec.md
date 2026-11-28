# ftng-ls Specification

## Purpose

Листинг поддерживаемых медиафайлов для pipe-команд ftng.

## ADDED Requirements

### Requirement: List supported files

`ftng ls` SHALL выводить только поддерживаемые phtools/ftng типы файлов и
пропускать hidden, каталоги и unsupported extensions.

#### Scenario: Mixed directory
- **WHEN** в каталоге есть `a.jpg`, `b.CR2`, `.hidden.jpg`, `note.txt`
- **THEN** вывод содержит `a.jpg` и `b.CR2`, но не hidden/note

### Requirement: Masks and recursion

`ftng ls` SHALL принимать каталоги и glob-маски, а `-R` SHALL включать
подкаталоги.

#### Scenario: Recursive range
- **WHEN** запущено `ls -R --range 01..02`
- **THEN** вывод содержит `IMG_0001.jpg` и `IMG_0002.jpg`, но не `IMG_0007.jpg`

### Requirement: Deterministic output

Вывод SHALL быть отсортирован case-insensitively и не содержать дубликатов.

#### Scenario: Duplicate masks
- **WHEN** две маски совпадают с одним файлом
- **THEN** путь выводится один раз

### Requirement: Supported types

`--supported-types` SHALL печатать расширения, включая `cr2`.

#### Scenario: CR2
- **WHEN** запущено `ftng ls --supported-types`
- **THEN** вывод содержит строку `cr2`

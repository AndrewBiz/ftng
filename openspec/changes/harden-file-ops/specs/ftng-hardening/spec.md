# ftng-hardening Specification

## Purpose

Устойчивость file-ops к реальным путям и именам.

## ADDED Requirements

### Requirement: Preserve path spaces

stdin processing MUST сохранять пробелы в начале и конце имени файла.

#### Scenario: Leading space
- **WHEN** путь ` leading .jpg` передан в `move`
- **THEN** файл с этим именем перемещается

### Requirement: Long names

Временные файлы move/backup MUST не добавлять длинный суффикс к basename.

#### Scenario: 180-char stem
- **WHEN** файл с длинным именем копируется в backup
- **THEN** копия создаётся без ENAMETOOLONG

### Requirement: Duplicate names

Duplicate basename в batch MUST не перезаписывать первый файл.

#### Scenario: Two photo.JPG
- **WHEN** два разных `photo.JPG` перемещаются в один target
- **THEN** первый остаётся, второй даёт collision error, exit 1

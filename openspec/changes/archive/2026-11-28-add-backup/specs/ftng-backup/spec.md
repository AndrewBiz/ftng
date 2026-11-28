# ftng-backup Specification

## Purpose

Копирование входных файлов в backup-каталог с сохранением времени файла.

## ADDED Requirements

### Requirement: Backup directory

`ftng backup [-b DIR]` SHALL использовать `DIR` (по умолчанию `./backup`) и
создавать его, если он отсутствует.

#### Scenario: Default
- **WHEN** `backup` запущен без `-b`
- **THEN** копии попадают в `./backup`

### Requirement: Preserve mtime

Копия SHALL сохранять mtime (и atime) исходного файла.

#### Scenario: Timestamp
- **WHEN** source имеет mtime `2020-01-02 03:04:05`
- **THEN** backup-файл имеет тот же mtime

### Requirement: Filter output

stdout SHALL содержать исходные пути, а не пути копий.

#### Scenario: Pipeline
- **WHEN** `ftng ls | ftng backup` выполняется
- **THEN** stdout можно передать в `move` без замены путей

### Requirement: Collisions

Существующий backup-файл MUST быть ошибкой без `--force`.

#### Scenario: Existing copy
- **WHEN** `backup/photo.JPG` уже существует
- **THEN** без `--force` файл не перезаписывается

### Requirement: Dry-run

`--dry-run` MUST не создавать каталог и не копировать файлы.

#### Scenario: Dry run
- **WHEN** `--dry-run` передан
- **THEN** stdout содержит исходные пути, но backup-каталог не создаётся

# ftng-fixfmd Specification

## Purpose

Установка `FileModifyDate` из даты в стандартном имени.

## ADDED Requirements

### Requirement: Set mtime

`ftng fixfmd` SHALL устанавливать mtime файла в дату из полного стандартного
имени.

#### Scenario: Standard name
- **WHEN** `20010101-010101_ANB file.JPG` передан в `fixfmd`
- **THEN** mtime равен `2001-01-01 01:01:01` в локальной зоне

### Requirement: Keep content and atime

Команда MUST не менять содержимое и atime файла.

#### Scenario: atime
- **WHEN** mtime обновляется
- **THEN** atime остаётся прежним

### Requirement: Filter output

stdout SHALL содержать исходные пути.

#### Scenario: Pipeline
- **WHEN** `ls | fixfmd` выполняется
- **THEN** stdout можно передать следующей команде без замены путей

### Requirement: No-run

`-N/--no-run` MUST не менять mtime.

#### Scenario: Dry run
- **WHEN** `fixfmd -N` передан
- **THEN** mtime файла остаётся прежним

### Requirement: Reject non-standard names

Имя без полной даты/времени MUST давать per-file error и exit 1.

#### Scenario: Bad name
- **WHEN** `DSC0001.JPG` передан в `fixfmd`
- **THEN** stderr содержит `wrong date-time-in-the-name`

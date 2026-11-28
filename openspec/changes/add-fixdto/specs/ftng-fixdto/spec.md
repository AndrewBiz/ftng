# ftng-fixdto Specification

## Purpose

Запись `DateTimeOriginal` из даты в стандартном имени файла.

## ADDED Requirements

### Requirement: Standard name only

`fixdto` MUST требовать полную дату и время в стандартном имени.

#### Scenario: Bad name
- **WHEN** `DSC03313.JPG` передан в `fixdto`
- **THEN** файл не меняется, stderr содержит `wrong date-time-in-the-name`

### Requirement: Write DateTimeOriginal

`fixdto` SHALL записывать `DateTimeOriginal` из имени.

#### Scenario: Basic
- **WHEN** `20160927-224500_ANB DSC03313.JPG` передан в `fixdto`
- **THEN** `DateTimeOriginal` становится `2016:09:27 22:45:00`

### Requirement: CreateDate only if present

`CreateDate` SHALL обновляться только если он уже существовал в EXIF.

#### Scenario: Existing CreateDate
- **WHEN** файл имеет `CreateDate`
- **THEN** он получает ту же дату, что и `DateTimeOriginal`

#### Scenario: Missing CreateDate
- **WHEN** `CreateDate` отсутствует
- **THEN** он не создаётся

### Requirement: No-run

`-N/--no-run` MUST не менять файл.

#### Scenario: Dry run
- **WHEN** `fixdto -N` передан
- **THEN** файл остаётся байт-в-байт прежним

### Requirement: Unsupported formats

MTS и другие неподдерживаемые форматы MUST давать явную ошибку и exit 1.

#### Scenario: MTS
- **WHEN** стандартный MTS передан в `fixdto`
- **THEN** stderr содержит `date writing is not supported`, exit 1

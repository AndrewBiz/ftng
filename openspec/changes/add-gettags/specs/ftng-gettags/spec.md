# ftng-gettags Specification

## Purpose

Вывод тегов файла в phtools-style отчёте.

## ADDED Requirements

### Requirement: Default report

`ftng gettags` SHALL печатать выбранные phtools-группы и теги.

#### Scenario: Photo
- **WHEN** JPEG передан в `gettags`
- **THEN** stdout содержит `******** FILE`, `FileModifyDate` и группы
  `DateTimeOriginal`, `CreateDate`, `Keywords`, `GpsCreated`

### Requirement: NIL and EMPTY

Отсутствующий тег SHALL печататься как `NIL`, пустое значение — `EMPTY`.

#### Scenario: Missing tag
- **WHEN** у файла нет `City`
- **THEN** строка `City` содержит `NIL`

### Requirement: Full dump

`--full_dump` SHALL печатать системные поля и все теги файла.

#### Scenario: Full
- **WHEN** передан `--full_dump`
- **THEN** stdout содержит `ExifToolVersion`, `FileSize`, `FileType`,
  `MIMEType` и теги метаданных

### Requirement: Sink

stdout SHALL содержать только отчёт; ошибки — в stderr; exit 1 при ошибках.

#### Scenario: Broken file
- **WHEN** передан пустой/нечитаемый файл
- **THEN** stderr содержит ошибку, batch завершается exit 1

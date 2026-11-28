# ftng-rename-basic Specification

## Purpose

Базовое переименование медиафайлов в стандартное имя ftng.

## ADDED Requirements

### Requirement: Rename camera names

`ftng rename -a NICK` SHALL переименовывать камерное имя в
`YYYYmmdd-HHMMSS_AAA ORIGINAL.EXT`.

#### Scenario: EXIF date
- **WHEN** файл `DSC03455.JPG` имеет `DateTimeOriginal=2013:01:08 12:41:45`
- **THEN** результат — `20130108-124145_ANB DSC03455.JPG`

### Requirement: Date priority

При отсутствии готового стандартного имени дата SHALL выбираться по
приоритету EXIF/IPTC/XMP/Apple/QuickTime/FileModifyDate.

#### Scenario: IPTC
- **WHEN** есть IPTC DateCreated=2002:02:02 и TimeCreated=02:02:02
- **THEN** имя содержит `20020202-020202`

### Requirement: Idempotent author change

Стандартное имя SHALL сохранять дату и original при смене автора.

#### Scenario: Author
- **WHEN** `20130108-124145_OLD DSC03455.JPG` переименовывается в `ANB`
- **THEN** результат — `20130108-124145_ANB DSC03455.JPG`

### Requirement: Dry-run and collisions

`--dry-run` MUST не менять диск; существующий target без `--force` MUST
давать ошибку.

#### Scenario: Dry-run
- **WHEN** запущено `rename --dry-run`
- **THEN** исходный файл остаётся, target только печатается

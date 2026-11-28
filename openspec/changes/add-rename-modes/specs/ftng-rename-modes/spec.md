# ftng-rename-modes Specification

## Purpose

Дополнительные режимы `ftng rename`, заменяющие `phrename`.

## ADDED Requirements

### Requirement: Clean

`--clean` SHALL возвращать original из стандартного имени и срезать
`--header` в начале.

#### Scenario: Standard
- **WHEN** `20130101-005311_ANB DSC00001.JPG` переименовывается с `--clean`
- **THEN** результат — `DSC00001.JPG`

### Requirement: Shift time

`--shift-time SECONDS` SHALL менять дату только в стандартном имени.

#### Scenario: Shift
- **WHEN** `20130103-103254_ANB DSC03313.JPG` получает `--shift-time 100`
- **THEN** результат — `20130103-103434_ANB DSC03313.JPG`

#### Scenario: Non-standard
- **WHEN** имя не стандартное
- **THEN** команда сообщает ошибку для файла и завершает batch с exit 1

### Requirement: Manual date

`--manual-date` SHALL применять дату к нестандартным именам, добавлять
`--header` и увеличивать дату на `--shift-time` после каждого
переименования. Стандартное имя MUST оставаться неизменным и не двигать
manual-часы.

#### Scenario: Step
- **WHEN** два нестандартных файла получают `--manual-date 20171029-204805 -s 3600`
- **THEN** второй файл получает `20171029-214805`

### Requirement: Forced tag

`-t TAG` SHALL использовать указанный тег вместо обычного приоритета.

#### Scenario: ModifyDate
- **WHEN** указан `-t ModifyDate`
- **THEN** дата берётся из `ModifyDate`, даже если есть `DateTimeOriginal`

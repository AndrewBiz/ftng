# ftng-name-contract Specification

## Purpose

Единый контракт разбора и форматирования имён ftng.

## ADDED Requirements

### Requirement: Parse canonical name

`ParsedName::parse` SHALL разбирать `YYYYmmdd-HHMMSS_AAA ORIGINAL` на дату,
время, автора и original.

#### Scenario: Canonical
- **WHEN** разбирается `20130108-124145_ANB DSC03455`
- **THEN** date=2013-01-08, time=12:41:45, author=ANB, original=DSC03455

### Requirement: Parse legacy forms

Парсер SHALL поддерживать короткое время (`HHMM`), дату без времени, год,
`[ID]` и `{FLAGS}`.

#### Scenario: Short time
- **WHEN** разбирается `20130108-1241 old.jpg`
- **THEN** author отсутствует, original=`old.jpg`

#### Scenario: ID and flags
- **WHEN** разбирается `20240101-010203_ANB[42]{LIVE} party`
- **THEN** id=42, flags=LIVE, original=party

### Requirement: Author validation

Author SHALL быть 3–6 ASCII буквами и нормализоваться в uppercase.

#### Scenario: Lowercase
- **WHEN** author=`abc`
- **THEN** canonical содержит `ABC`

### Requirement: Format canonical name

`format_standard` SHALL выдавать `YYYYmmdd-HHMMSS_AAA ORIGINAL` и сохранять
`[ID]`/`{FLAGS}`.

#### Scenario: Round trip
- **WHEN** разобрано и отформатировано canonical-имя
- **THEN** результат совпадает с исходным

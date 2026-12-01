# Proposal

## Why

`gettags` в стандартном (не `--full_dump`) отчёте не показывает Apple
`CreationDate`, хотя `--full_dump` его уже выводит. В результате при просмотре
MOV/iPhone-видео пользователь не видит локальное время создания, которое
отличается от UTC `CreateDate`.

## What Changes

- В стандартный отчёт `gettags` добавляется тег `CreationDate`.
- Значение берётся из нативного etng-тега `CreationDate` (Apple
  `Keys:CreationDate` для MOV); при отсутствии — `NIL`.
- Строка размещается в существующей группе `CreateDate`, рядом с `CreateDate`.
- `--full_dump` не меняется.

## Capabilities

### New Capabilities

<!-- нет -->

### Modified Capabilities

- `ftng-gettags`: в стандартный отчёт добавляется `CreationDate`.

## Impact

- `crates/ftng-core/src/ops/gettags.rs`: группа `CreateDate` и классификация даты.
- Тесты `gettags` и `docs/contract.md`/`CHANGELOG.md`.

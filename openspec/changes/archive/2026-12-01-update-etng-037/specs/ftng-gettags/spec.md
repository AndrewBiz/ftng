# ftng-gettags Delta

## ADDED Requirements

### Requirement: Native Canon CR3 metadata

`gettags --full_dump` SHALL выводить нативные Canon CR3-теги из `etng-core`
без делегирования exiftool.

#### Scenario: Canon EOS R6 CR3

- **WHEN** выполнен `ftng gettags --full_dump canon-r6.cr3`
- **THEN** вывод содержит `FocusDistanceUpper`, `FocusDistanceLower` и `DOF`
- **AND** в stderr нет сообщения о fallback на exiftool

# ftng-gettags Delta

## ADDED Requirements

### Requirement: Array class

`gettags` SHALL печатать `(Array)` для многозначных тегов etng.

#### Scenario: Keywords
- **WHEN** etng отдаёт `Keywords` как массив из двух значений
- **THEN** строка содержит `(Array)` и значения через `, `

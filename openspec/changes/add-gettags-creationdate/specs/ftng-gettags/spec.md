# Spec Delta

## ADDED Requirements

### Requirement: CreationDate tag

Стандартный отчёт `ftng gettags` SHALL печатать тег `CreationDate` в группе
`CreateDate`, если etng прочитал его из файла.

#### Scenario: Apple MOV

- **WHEN** MOV содержит `Keys:CreationDate = 2016:12:06 20:41:46+03:00`
- **THEN** в группе `CreateDate` есть строка `CreationDate` с этим значением

#### Scenario: Missing tag

- **WHEN** у файла нет `CreationDate`
- **THEN** строка `CreationDate` содержит `NIL`

#### Scenario: Full dump unchanged

- **WHEN** передан `--full_dump`
- **THEN** `CreationDate` по-прежнему выводится из полного набора тегов

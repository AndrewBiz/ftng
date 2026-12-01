# Spec Delta

## MODIFIED Requirements

### Requirement: Move to target

`ftng move [-t/--target TARGET_FOLDER] [FILE...]` SHALL переносить файлы в
существующий каталог; `--target` по умолчанию — текущий каталог. Если файлы
переданы позиционными аргументами, target MUST задаваться через `-t`; stdin
читается только при отсутствии файлов.

#### Scenario: Basic

- **WHEN** `ftng move -t target photo.jpg` передаёт файл аргументом
- **THEN** файл оказывается в `target/photo.jpg`

#### Scenario: Stdin fallback

- **WHEN** `ftng move -t target` не получает файлов, а stdin содержит `photo.jpg`
- **THEN** файл переносится в `target/photo.jpg`

#### Scenario: Piped input ignored

- **WHEN** `ftng move -t target photo.jpg` получает ещё и `other.jpg` на stdin
- **THEN** переносится только `photo.jpg`

# ftng-cli-diagnostics Specification

## Purpose

Каноническая диагностика CLI ftng: каждое runtime-сообщение в stderr показывает, какая подкоманда его выдала.

## Requirements

### Requirement: Command-prefixed diagnostics

Все runtime-сообщения ftng в stderr SHALL начинаться с `ftng <command>:`, где
`<command>` — каноническое имя подкоманды, а не имя symlink-алиаса.

#### Scenario: Rename diagnostic

- **WHEN** `ftng rename -a anb file.jpg` печатает сообщение о выборе даты
- **THEN** строка stderr начинается с `ftng rename:`

#### Scenario: Per-file error

- **WHEN** `ftng gettags` получает нечитаемый файл через stdin
- **THEN** сообщение об ошибке начинается с `ftng gettags:`

#### Scenario: Alias diagnostic

- **WHEN** `phrename` запущен как symlink на `ftng` и печатает runtime-ошибку
- **THEN** stderr начинается с `ftng rename:`, а не `ftng phrename:` или `phrename:`

#### Scenario: Command-level failure

- **WHEN** `ftng fixdto` завершает batch с ошибками файлов
- **THEN** итоговая ошибка в stderr начинается с `ftng fixdto:`

# ftng-bootstrap Specification

## Purpose

Начальный каркас `ftng`: workspace, CLI-поверхность, контракт и CI.

## ADDED Requirements

### Requirement: Workspace builds

Проект SHALL собираться как Rust workspace с `ftng-core` и `ftng-cli` без
Ruby, Cucumber и внешнего exiftool.

#### Scenario: Clean build
- **WHEN** выполняется `cargo build --workspace`
- **THEN** сборка завершается успешно

### Requirement: CLI identificates itself

`ftng` SHALL поддерживать `--version` и `--help` и показывать объявленные
команды.

#### Scenario: Version
- **WHEN** выполняется `ftng --version`
- **THEN** выводится версия `0.1.0`

#### Scenario: Help
- **WHEN** выполняется `ftng --help`
- **THEN** вывод содержит `ls`, `rename`, `move`, `backup`, `fixdto`,
  `fixfmd`, `gettags`

### Requirement: Unimplemented commands fail explicitly

В bootstrap команды без реализации MUST завершаться ненулевым кодом и
сообщением `not implemented yet`.

#### Scenario: Placeholder command
- **WHEN** выполняется `ftng ls`
- **THEN** код возврата ненулевой, stderr содержит `not implemented yet`

### Requirement: Contract is documented

Репозиторий SHALL содержать `docs/contract.md` с именем, приоритетом дат,
типами файлов и правилами команд.

#### Scenario: Contract file
- **WHEN** открыт `docs/contract.md`
- **THEN** он описывает стандартное имя и Apple-исключение для MOV

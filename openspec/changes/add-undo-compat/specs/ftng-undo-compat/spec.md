# ftng-undo-compat Specification

## Purpose

Совместимость ftools `ftstd --undo` с ftng.

## ADDED Requirements

### Requirement: Undo flag

`ftng rename --undo` SHALL возвращать стандартное имя к original через
режим clean.

#### Scenario: Standard name
- **WHEN** `20130108-124145_ANB DSC03455.JPG` передан с `--undo`
- **THEN** результат — `DSC03455.JPG`

### Requirement: Conflicts

`--undo` MUST конфликтовать с авторскими и режимными флагами.

#### Scenario: Author
- **WHEN** переданы `--undo -a anb`
- **THEN** clap завершает команду usage-ошибкой

### Requirement: Alias

`ftstd --undo` SHALL работать через argv0 alias.

#### Scenario: ftstd
- **WHEN** symlink `ftstd` вызван с `--undo`
- **THEN** выполняется откат к original

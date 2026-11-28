# ftng-cli-compat Specification

## Purpose

Запуск команд ftng под именами phtools/ftools.

## ADDED Requirements

### Requirement: Alias dispatch

Бинарник SHALL определять подкоманду по basename argv0.

#### Scenario: phls
- **WHEN** `phls` запущен как symlink на `ftng`
- **THEN** выполняется `ftng ls`

#### Scenario: phrename
- **WHEN** `phrename -a anb` запущен
- **THEN** выполняется `ftng rename -a anb`

### Requirement: Version

Алиасы SHALL принимать `-v`/`-V`/`--version` и печатать версию ftng.

#### Scenario: Version
- **WHEN** `phrename -v`
- **THEN** stdout — `ftng <version>`, exit 0

### Requirement: Installer

`scripts/install-aliases.sh` SHALL создавать symlink-и для всех алиасов.

#### Scenario: Install
- **WHEN** скрипт запущен с путём к ftng
- **THEN** рядом появляются `ftls`, `ftstd`, `phls`, `phrename`, `phmove`,
  `phbackup`, `phfixdto`, `phfixfmd`, `phgettags`

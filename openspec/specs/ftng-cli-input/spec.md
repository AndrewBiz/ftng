# ftng-cli-input Specification

## Purpose

Единое правило ввода файлов для ftng: команда принимает файлы аргументами, а stdin используется только когда аргументов нет.

## Requirements

### Requirement: Direct file arguments

Команды `rename`, `move`, `backup`, `fixdto`, `fixfmd` и `gettags` SHALL
принимать один или несколько путей в позиционных аргументах `FILE...`.

#### Scenario: Single file

- **WHEN** `ftng gettags photo.jpg` передан путь в аргументе
- **THEN** команда обрабатывает `photo.jpg` без чтения stdin

#### Scenario: Multiple files

- **WHEN** `ftng fixfmd 20240101-120000_ANB a.jpg 20240101-120000_ANB b.jpg`
  получает два файла
- **THEN** оба файла обрабатываются в порядке аргументов

### Requirement: Arguments override stdin

Если задан хотя бы один позиционный файл, команда MUST NOT читать stdin, даже
если stdin содержит данные.

#### Scenario: Piped input ignored

- **WHEN** `echo other.jpg | ftng gettags photo.jpg` получает и аргумент, и pipe
- **THEN** обрабатывается только `photo.jpg`, а `other.jpg` игнорируется

#### Scenario: Empty arguments

- **WHEN** `ftng gettags` не получает файлов и stdin не является терминалом
- **THEN** пути читаются из stdin, как раньше

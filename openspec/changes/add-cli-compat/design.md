# Design

## D1. Dispatch

`normalize_argv` берёт `file_stem` argv0 (работает и для `phrename.exe`),
ищет в таблице и вставляет имя подкоманды на позицию 1. Дальше обычный clap
разбирает `ftng <command> ...`.

## D2. Version

В alias-режиме `-v`, `-V`, `--version` перехватываются до clap и печатают
`ftng <version>`; иначе clap отверг бы флаг у подкоманды. `-h`/`--help`
проходят в подкоманду.

## D3. Aliases

`ftls→ls`, `ftstd→rename`, `phls→ls`, `phrename→rename`, `phmove→move`,
`phbackup→backup`, `phfixdto→fixdto`, `phfixfmd→fixfmd`, `phgettags→gettags`.

## D4. Install

`scripts/install-aliases.sh [BIN]` создаёт относительные symlink-и в каталоге
бинаря. Windows symlink-и не гарантированы; alias dispatch всё равно работает,
если exe скопирован под нужным именем.

## Risks

- Help/usage показывает канонический `ftng rename`, не `phrename`.
- `ftstd` не реализует ftools-специфичный `--undo`; неизвестный флаг — ошибка.

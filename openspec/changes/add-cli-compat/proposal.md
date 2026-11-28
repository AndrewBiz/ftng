# Proposal

## Why

Чтобы заменить phtools/ftools без переучивания скриптов, нужны argv0-алиасы:
`phls`, `phrename`, `phmove`, `phbackup`, `phfixdto`, `phfixfmd`,
`phgettags`, `ftls`, `ftstd`.

## What Changes

- Один бинарник `ftng` определяет алиас по basename argv0 и добавляет
  соответствующую подкоманду.
- `phrename -a anb` работает как `ftng rename -a anb`; `-v`/`--version`
  печатает версию в alias-режиме.
- `scripts/install-aliases.sh` ставит symlink-и рядом с бинарником.
- Windows: тот же dispatch, если exe запущен под alias-именем; установщик
  symlink-ов — Unix shell.

## Capabilities

### New Capabilities

- `ftng-cli-compat`: argv0-алиасы без изменения CLI.

## Impact

- `crates/ftng-cli/src/main.rs`
- `scripts/install-aliases.sh`
- README, docs/contract.md, CHANGELOG.

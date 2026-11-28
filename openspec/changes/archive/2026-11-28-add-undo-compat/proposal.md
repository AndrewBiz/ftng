# Proposal

## Why

`ftstd --undo` из ftools-rs не работал через alias `ftstd`: alias разворачивал
команду в `ftng rename`, но флага `--undo` там не было. Откат по смыслу уже
реализован через `--clean`, поэтому нужен совместимый флаг без новой логики.

## What Changes

- `ftng rename --undo` — синоним `--clean` для возврата к original.
- Флаг конфликтует с `-a`, `-c`, `-t`, `-s`, `-m`, `-H`.
- `ftstd --undo` работает через argv0 alias.
- `--dry-run`/`--force` остаются общими.

## Capabilities

### New Capabilities

- `ftng-undo-compat`: ftools-совместимый флаг отката.

## Impact

- `crates/ftng-cli/src/main.rs`
- CLI tests, README/docs.

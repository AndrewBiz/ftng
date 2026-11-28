# Design

## D1. Реализация

`--undo` не получает отдельный `RenameMode`: `clean_mode = args.clean ||
args.undo`, дальше используется существующий `RenameMode::Clean`. Это
гарантирует одинаковое поведение с `phrename --clean`.

## D2. Конфликты

clap `conflicts_with_all` запрещает `--undo` с автором, clean, tag, shift,
manual-date и header. `--debug`, `--dry-run`, `--force` разрешены.

## D3. Alias

`ftstd` уже отображается на `rename`, поэтому `ftstd --undo` проходит через
обычный argv0 dispatch.

## Risks

- `--undo` на non-standard имени ведёт себя как `--clean`: обычно no-op.
- Help показывает `--undo` рядом с `--clean`; это осознанно.

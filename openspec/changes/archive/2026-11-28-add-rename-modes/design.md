# Design

## D1. Режимы

`RenameMode` — явный enum: `Standard`, `Clean`, `ShiftTime`, `Manual`.
CLI выбирает один режим и отклоняет несовместимые комбинации до чтения
stdin.

## D2. Clean

Target — `ParsedName::original`; для нестандартного имени — весь stem.
`--header` срезается только в начале original. `[ID]`/`{FLAGS}` — часть
стандартного суффикса, при clean не сохраняются (phtools-совместимо).

## D3. Shift-time

Требуется полное стандартное имя с автором. Дата из имени + seconds;
seconds ≠ 0; ID/flags сохраняются. Нестандартное имя — ошибка.

## D4. Manual

Для нестандартного имени дата берётся из `--manual-date`, original =
header + clean original. `--shift-time` — шаг; CLI увеличивает часы только
после реально применённого manual-переименования. Если имя уже стандартное,
оно возвращается без изменений и часы не двигаются (phtools).

## D5. Tag

`resolve_tag` ищет тег по имени/группе; `DateCreated` и
`DigitalCreationDate` комбинируются с Time-полями. `FileModifyDate`
дополнительно берётся из mtime. Ошибка тега — per-file error, exit 1.

## Risks

- Manual-режим на стандартном имени намеренно не применяет `--header`.
- `-t` с несуществующим тегом даёт exit 1, phtools — exit 0; это осознанное
  отличие в пользу pipe-friendly ошибок.

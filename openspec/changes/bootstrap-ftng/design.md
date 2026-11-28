# Design

## D1. Workspace

`ftng-core` содержит контракт и операции; `ftng-cli` — только разбор CLI и
вывод. `ftng-core` зависит от `etng-core` tag `v0.28.1` и не вызывает
внешние процессы.

## D2. CLI surface

Один бинарник `ftng` с subcommands. В bootstrap команды объявлены, но
возвращают явную ошибку `not implemented yet`; это честный каркас, а не
скрытая заглушка. Алиасы `ftls`/`std`/`ph*` появятся в `add-cli-compat`.

## D3. Contract first

`docs/contract.md` фиксирует:

- каноническое имя и legacy-формы;
- author 3–6, выход сохраняет введённую длину;
- phtools-приоритет дат + Apple `Keys:CreationDate` раньше
  `QuickTime:CreateDate`;
- CR2 как осознанное расширение;
- MTS read-only;
- collision = ошибка, `--force` отдельно;
- `--dry-run` для всех изменяющих команд.

## D4. OpenSpec

Каждая последующая возможность — отдельный change с capability spec.
Bootstrap создаёт только `ftng-bootstrap`; команды не получают
преждевременных spec.

## Risks

- `etng-core` меняет API: версия закреплена тегом, обновление — отдельный
  change.
- Bootstrap CLI с заглушками может выглядеть функциональным; README и
  `--help` явно отмечают статус.
- Apple-дата меняет поведение phtools; это зафиксировано в
  `docs/compatibility.md`.

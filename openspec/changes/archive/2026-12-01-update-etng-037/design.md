# Design

## Context

`ftng` использует `etng-core` как единственный metadata backend. В `etng`
0.37.0 CR3 читается нативно: вложенные Canon-таблицы, CanonCustom, focus
distance, DOF/Lens и warnings для усечённого `mdat`.

## Goals / Non-Goals

**Goals:**

- Обновить pin `etng-core` до `v0.37.0`.
- Убедиться, что `gettags --full_dump` отдаёт новые CR3-теги без fallback.
- Выпустить ftng 0.10.0.

**Non-Goals:**

- Дублировать Canon-парсер в ftng.
- Менять формат обычного `gettags` (без `--full_dump`).

## Decisions

### D1. Pin on the released tag

`etng-core` остаётся git-зависимостью с тегом `v0.37.0`; локальный path/patch
не используется. Это сохраняет воспроизводимость CI.

### D2. Проверка через существующий `gettags`

Новые теги уже приходят из `FileReport`; ftng не добавляет собственных
Composite-расчётов. Проверка — `gettags --full_dump` на `canon-r6.cr3` и
отсутствие fallback-предупреждений.

## Risks / Trade-offs

- **[CR3 warnings]** → усечённый `mdat` даёт warning и exit code 1, но
  `gettags` должен сохранить валидный вывод; тест проверяет payload отдельно.
- **[Tag names]** → `gettags` показывает имена без группы; проверяем
  `FocusDistanceUpper` и `DOF` в full dump.

## Migration Plan

Только обновление зависимости и версии ftng; откат — вернуть `v0.36.0`.

# Design

## Context

См. `proposal.md — Why`. `gettags` рендерит фиксированный список `GROUPS`;
`--full_dump` уже проходит по всем `report.tags` и поэтому `CreationDate`
виден только там. `class_name`/`is_date_tag` определяют отображение дат.

## Goals / Non-Goals

**Goals:**

- Показать `CreationDate` в обычном отчёте без изменения `--full_dump`.
- Использовать нативное значение etng, не добавлять собственный парсинг Apple
  keys.

**Non-Goals:**

- Не менять приоритет `rename`/`fixdto` и не писать `CreationDate`.
- Не менять формат остальных групп.

## Decisions

1. **Добавить `CreationDate` в существующую группу `CreateDate`.** Это
   сохраняет компактный phtools-style отчёт и не создаёт группу из одного
   тега. Порядок: `CreateDate`, затем `CreationDate`, затем остальные поля
   группы.
2. **Добавить `CreationDate` в `is_date_tag`.** Значение — дата с offset;
   стандартный отчёт печатает `(DateTime)`, full dump — ту же классификацию.
   Если значение отсутствует, `render_report` выдаёт `NIL` по общему правилу.
3. **Никакой отдельной логики для MOV.** etng уже нормализует Apple
   `Keys:CreationDate` в тег `CreationDate`; ftng только отображает его.

## Risks / Trade-offs

- [Файл содержит `CreationDate`, но это не дата] → Значение всё равно
  отображается как прочитано; `is_date_tag` влияет только на class.
- [Дубли `CreationDate` из разных групп] → `report.tags` уже дедуплицируется
  по имени при рендере; берётся первое значение, как для остальных тегов.

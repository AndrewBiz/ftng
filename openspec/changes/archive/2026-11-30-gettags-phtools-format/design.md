# Design

## D1. Rendering only

Изменения только в `render_tag`/`render_full`; модель etng и JSON не
меняются. Для GPS координат числовая точность ограничена тем, что etng уже
отдаёт decimal, поэтому 4-й знак секунд может отличаться от phtools.

## D2. DateCreated

Если `DateCreated` — только дата, а `TimeCreated` есть, выводится composite
`YYYY:MM:DD HH:MM:SS`; формат времени ftng (exiftool) сохраняется.

## Risks

- `GPSAltitude` phtools усекает, а не округляет; сделано `trunc`, иначе
  12.178 → 12.2 вместо 12.1.

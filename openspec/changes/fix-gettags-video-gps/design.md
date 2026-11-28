# Design

## D1. Derived GPS

В `render_report` для отсутствующего GPS-тега вызывается `derived_gps`:

- `GPSPosition` — из `GPSCoordinates` либо из `GPSLatitude, GPSLongitude`;
- `GPSLatitude`/`GPSLongitude`/`GPSAltitude` — из частей `GPSCoordinates`;
- `*Ref` — из последнего токена координаты/строки высоты.

Прямые теги всегда имеют приоритет; fallback только заполняет `NIL`.

## D2. Bytes

`tag_value` использует `tag.print`, кроме binary-заглушки. Для `Value::Bytes`
пробует UTF-8 и отвергает строки с управляющими символами. Это возвращает
`Keywords`, но не ломает бинарные значения.

## D3. Limits

MTS не отдаёт высоту в native-тегах; `GPSAltitude` остаётся `NIL`. Это
ограничение etng, не ftng; записать его в отчёт аудита.

## Risks

- Формат координат не побайтово совпадает с exiftool; проверяются значения и
  отсутствие NIL, а не точное форматирование.

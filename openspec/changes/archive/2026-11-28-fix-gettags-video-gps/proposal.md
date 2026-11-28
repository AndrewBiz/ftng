# Proposal

## Why

Корпусный аудит 0.3.0 показал, что `gettags` печатает `NIL` для GPS-полей
видео, хотя exiftool/phtools видят `GPSCoordinates` (MOV) или отдельные
GPSLatitude/Longitude (MTS). Также UTF-8 значения в `Value::Bytes`
(`Keywords`) печатались как `(Binary data …)`.

## What Changes

- `gettags` синтезирует недостающие поля группы `GpsCreated` из
  `GPSCoordinates` или отдельных GPS-тегов.
- Ref-поля приводятся к phtools-форме (`North`/`South`, `East`/`West`).
- `Value::Bytes`, содержащий печатный UTF-8, выводится текстом.
- Добавлены unit-тесты на video GPS и UTF-8 bytes.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: заполнение GPS-группы для видео и печатных bytes.

## Impact

- `crates/ftng-core/src/ops/gettags.rs`
- CHANGELOG.

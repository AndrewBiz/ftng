# Design

## D1. Pin

Обновляем git-тег etng-core до `v0.29.0`; API `FileReport`/`Tag` не менялся,
поэтому ftng-код не правится.

## D2. Behavior

`gettags` использует native GPS-теги etng; MTS теперь отдаёт
`GPSAltitude = 5.853` и `GPSAltitudeRef = Below Sea Level`. Fallback ftng
для `GPSCoordinates` остаётся для MOV.

## Risks

- Старые etng-парсеры MTS без 0xba дают NIL; это ожидаемо.
- Float/Integer классы отличаются от phtools String — известное ограничение.

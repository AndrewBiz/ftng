# Proposal

## Why

После перехода на etng 0.35.1 `gettags` читает весь корпус, но GPS и
`DateCreated` выводятся в exiftool-стиле, а не в phtools-стиле. Это даёт 201
различие при сравнении с oracle.

## What Changes

- GPS-координаты: `50 50 7.7300 N` вместо `50 deg 50' 7.73"`.
- Высота: phtools-подобное усечение, `12.1 m Above Sea Level`, без `.0` у
  целых значений.
- `DateCreated` + `TimeCreated` → composite.
- В full dump MP4 показывается как `MP4`, не `MOV`.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: phtools-format.

## Impact

- `crates/ftng-core/src/ops/gettags.rs`, tests, README/CHANGELOG.

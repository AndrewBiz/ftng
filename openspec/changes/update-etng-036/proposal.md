# Proposal

## Why

etng 0.36.0 читает GPS из `moov/udta/©xyz` (Samsung/Android MP4). ftng должен
использовать это через существующий `gettags`, без собственного парсера.

## What Changes

- `etng-core` tag → v0.36.0.
- `gettags` показывает GPS у `20260215-183629_ANB 20260215_183602.mp4`.
- Релиз ftng 0.9.0.

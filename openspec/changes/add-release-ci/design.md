# Design

## D1. Trigger

Только `push` тега `v*`. Workflow не запускается на обычные коммиты; CI
отдельно проверяет качество кода.

## D2. Version guard

`Cargo.toml` workspace version сравнивается с тегом (`v` + version). Это
предотвращает публикацию 0.4.0 под тегом v0.4.1.

## D3. Build

Ubuntu runner + mingw-w64 + targets musl/windows-gnu; `xtask dist` выполняет
сборку, strip, упаковку и checksums. Артефакты сохраняются через
`actions/upload-artifact`.

## D4. Publish

`gh release create` с четырьмя ассетами; если релиз уже существует —
`gh release upload --clobber`, чтобы повторный запуск после сбоя не падал.

## Risks

- Windows-бинарь проверяется только сборкой/CI, не native-запуском.
- Release notes генерируются GitHub; при необходимости их можно править.

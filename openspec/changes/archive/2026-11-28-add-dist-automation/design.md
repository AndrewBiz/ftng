# Design

## D1. Command

`cargo run -p xtask -- dist` рассчитан на Linux-хост с rust targets
`x86_64-unknown-linux-musl`, `x86_64-pc-windows-gnu`, `mingw-w64`, `tar`, `zip`,
`sha256sum`.

## D2. Layout

`dist/ftng-<version>-<target>/` — staging. Linux: `ftng`, README, LICENSE,
`scripts/install-aliases.sh`. Windows: `ftng.exe`, README, LICENSE.
Архивы и `.sha256` лежат рядом в `dist/`.

## D3. Version

Версия берётся из `CARGO_PKG_VERSION` xtask, которая наследует workspace
version. Bump делается до запуска dist.

## D4. Checks

- `--locked` для сборки.
- strip: `strip` и `x86_64-w64-mingw32-strip`.
- checksum пересчитывается после упаковки; старые файлы удаляются.

## Risks

- Нет native Windows runner: mingw-бинарь проверяется Wine/CI.
- `dist` не публикует релиз; публикация остаётся `gh release create`.

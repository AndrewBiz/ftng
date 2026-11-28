# Versioning

Пока проект до 1.0, CLI считается контрактом: phtools-совместимость важнее
формальной свободы SemVer для `0.x`.

## Правила

- `0.MINOR.0` — новая команда, флаг, alias, поведение или артефакт сборки.
- `0.MINOR.PATCH` — исправление ошибки, документация, CI или упаковка без
  нового поведения.
- Несовместимое изменение до 1.0 — тоже `MINOR`, с явной пометкой в
  CHANGELOG и release notes.
- После 1.0 — обычный SemVer.

## Release checklist

1. Bump workspace version и CHANGELOG по правилу выше.
2. `cargo test --workspace`, `cargo fmt --all -- --check`,
   `cargo clippy --workspace --all-targets -- -D warnings`.
3. `cargo run -p xtask -- dist`; проверить `sha256sum -c *.sha256` в `dist/`.
4. Merge `release/v<version>` в `master`, tag на merged commit, push both
   remotes.
5. Пуш тега `v*` запускает release workflow; он собирает четыре ассета и
   публикует/обновляет GitHub Release.

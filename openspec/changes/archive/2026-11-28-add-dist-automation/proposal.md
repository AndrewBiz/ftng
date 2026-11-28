# Proposal

## Why

Сборка релизов была ручной: копирование бинарей, strip, tar/zip и sha256
делались командами в терминале; отсюда расхождения в содержимом архивов
(например, installer алиасов попал в Linux-архив только вручную).

## What Changes

- `xtask` crate с командой `dist`.
- Одна команда собирает musl + mingw, strip, пакеты, checksums.
- Linux-архив включает `scripts/install-aliases.sh`; Windows — без shell.
- `dist/` игнорируется git.

## Capabilities

### New Capabilities

- `ftng-dist`: воспроизводимая упаковка релиза.

## Impact

- `xtask/`, workspace members, `.gitignore`, README, release process.

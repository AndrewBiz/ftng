# Proposal

## Why

`xtask dist` уже собирает корректные артефакты, но публикация остаётся ручной:
нужно вручную запускать dist, скачивать/проверять файлы и создавать release.
Тег может уйти без ассетов или с устаревшей версией.

## What Changes

- GitHub Actions workflow по тегу `v*`.
- Проверка, что тег совпадает с workspace version.
- Сборка Linux musl + Windows gnu, checksums и загрузка артефактов.
- Публикация/обновление GitHub Release; повторный запуск использует
  `--clobber`.

## Capabilities

### New Capabilities

- `ftng-release-ci`: автоматическая сборка и публикация релиза.

## Impact

- `.github/workflows/release.yml`
- README/versioning docs.

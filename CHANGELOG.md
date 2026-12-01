# Changelog

## 0.11.0 — 2026-12-01

### Добавлено

- `gettags`, `fixdto`, `fixfmd`, `backup` и `move` принимают файлы
  позиционными аргументами; `rename` уже это умел. Если задан хотя бы один
  файл, stdin не читается.
- `gettags` показывает `CreationDate` в группе `CreateDate` (Apple
  `Keys:CreationDate`), если тег есть в файле.

### Изменено

- **BREAKING:** target для `ftng move` теперь задаётся только через
  `-t/--target DIR`; позиционные аргументы — файлы. Команда
  `ftng move TARGET` больше не означает target.

### Исправлено

- Runtime-диагностика в stderr теперь начинается с канонической подкоманды:
  `ftng rename:`, `ftng move:`, `ftng gettags:` и т. д. вместо общего
  `ftng:`; argv0-алиасы тоже печатают каноническое имя.

## 0.10.0 — 2026-12-01

### Изменено

- `etng-core` обновлён до v0.37.0: `gettags --full_dump` получает нативные
  Canon CR3-теги (`FocusDistanceUpper/Lower`, `DOF`, `Lens`, `LensID`,
  `DriveMode`, `ShootingMode`, CanonCustom) без exiftool-fallback.
- CR3 с усечённым `mdat` сохраняет доступный `JpgFromRaw` и выдаёт warning,
  не ломая `gettags`.

## 0.9.0 — 2026-11-30

### Изменено

- `etng-core` обновлён до v0.36.0: `gettags` показывает GPS из MP4
  `moov/udta/©xyz` (Samsung/Android).

## 0.8.1 — 2026-11-30

### Исправлено

- `gettags`: GPS в phtools-формате, усечение высоты, composite
  `DateCreated`+`TimeCreated`, MP4 в full dump.

## 0.8.0 — 2026-11-30

### Изменено

- `etng-core` обновлён до v0.35.1: поддержка старых MOV, MP4 `MSNV`/`avc1`,
  ORF, AVI и WAV в `gettags` (108/108 файлов корпуса без ошибок).

## 0.7.0 — 2026-11-28

### Изменено

- `etng-core` обновлён до v0.31.0; MOV GPS-поля берутся из нативных тегов,
  fallback-разбор `GPSCoordinates` удалён.

## 0.6.0 — 2026-11-28

### Добавлено

- `etng-core` обновлён до v0.30.0: `gettags` печатает многозначные
  `Keywords`/`By-line`/`Creator`/`Subject` как `(Array)`.

## 0.5.0 — 2026-11-28

### Добавлено

- `etng-core` обновлён до v0.29.0: `gettags` для MTS печатает
  `GPSAltitude`/`GPSAltitudeRef` из MDPM.

## 0.4.0 — 2026-11-28

### Добавлено

- GitHub Actions release workflow по тегу `v*`: version guard, сборка
  Linux musl + Windows gnu, checksums, artifact upload и публикация релиза.

## 0.3.1 — 2026-11-28

### Исправлено

- `gettags` заполняет GPS-группу видео из `GPSCoordinates` и отдельных
  GPS-тегов; ref-поля печатаются как `North`/`South`, `East`/`West`.
- Печатные UTF-8 значения в `Value::Bytes` (например, `Keywords`) больше не
  выводятся как `(Binary data …)`.
- MTS без native-высоты по-прежнему даёт `GPSAltitude NIL` — ограничение etng.

## 0.3.0 — 2026-11-28

### Добавлено

- `ftng rename --undo` — совместимость с `ftstd --undo`, синоним `--clean`.
- `xtask dist` — воспроизводимая сборка Linux musl + Windows gnu архивов,
  strip, `.sha256`; Linux-архив содержит alias-installer.

### Исправлено

- stdin больше не обрезает пробелы в начале/конце пути.
- Временные файлы move/backup используют короткое имя и не ломаются на
  длинных basename.

### Тесты

- `--undo` и `ftstd --undo`; Unicode, длинное имя, duplicate basename,
  leading-space путь.

## 0.2.7 — 2026-11-28

### Добавлено

- argv0-алиасы `ftls`, `ftstd`, `phls`, `phrename`, `phmove`, `phbackup`,
  `phfixdto`, `phfixfmd`, `phgettags`.
- Alias-режим принимает `-v`/`-V`/`--version`; `-h` показывает help команды.
- `scripts/install-aliases.sh` для symlink-установки.
- Unix integration tests: `phls` и `phrename -v`.

## 0.2.6 — 2026-11-28

### Добавлено

- `ftng gettags`: phtools-style выбранные группы, `NIL`/`EMPTY`,
  `--full_dump` с системными полями и всеми тегами.
- Классы `DateTime`/`String`/`Integer`/`Float`/`Rational`.
- `gettags` для битого файла даёт per-file error и exit 1.
- Все семь команд ftng реализованы.

## 0.2.5 — 2026-11-28

### Добавлено

- `ftng fixfmd`: mtime из стандартного имени, passthrough исходных путей.
- `-N/--no-run` (alias `--dry-run`); atime не меняется.
- Unit/CLI-тесты и phtools fixture check.

## 0.2.4 — 2026-11-28

### Добавлено

- `ftng fixdto`: запись `DateTimeOriginal` из стандартного имени.
- `CreateDate` обновляется только если уже существовал; отсутствующий не
  создаётся.
- `-N/--no-run` (alias `--dry-run`), явная ошибка MTS.
- Нативный etng writer вместо exiftool-скрипта; unit-тесты на synthetic TIFF.

## 0.2.3 — 2026-11-28

### Добавлено

- `ftng backup [-b DIR]`: копирование с сохранением mtime/atime, default
  `./backup`, passthrough исходных путей, `--dry-run`, `--force`.
- Атомарная копия через temp-файл; общий helper копирования для backup/move.
- phtools backup-сценарии и CLI-тесты.

## 0.2.2 — 2026-11-28

### Добавлено

- `ftng move [TARGET_FOLDER]` с `-a/--arrange`, `--dry-run`, `--force`.
- Раскладка RAW/VIDEO, удаление пустых подкаталогов, CR2 как RAW.
- Cross-device fallback: copy + mtime + удаление source после успеха.
- CLI/unit-тесты и phtools move-сценарии.

## 0.2.1 — 2026-11-28

### Добавлено

- Windows x64 (`x86_64-pc-windows-gnu`) ZIP с `ftng.exe`.
- `etng-core` обновлён до 0.28.2: системные поля без Unix-only API.
- CI job `windows-check` (`cargo test --workspace --no-run`).
- README: установка Windows x64, mingw-сборка.

## 0.2.0 — 2026-11-28

### Добавлено

- `rename --clean` с `--header`, `--shift-time`, `--manual-date` и шагом
  `--shift-time`, принудительный `--tag`.
- Manual-режим сохраняет уже стандартное имя и не двигает manual-часы.
- CLI-тесты clean/shift/manual и unit-тесты forced tag.

## 0.1.0 — 2026-11-28

### Добавлено

- Rust workspace `ftng` с `ftng-core` и `ftng-cli`.
- Контракт имён: canonical + legacy phtools, author 3–6, `[ID]`/`{FLAGS}`.
- `ftng ls`: маски, `-R`, `--range`, `--supported-types`, CR2.
- `ftng rename`: базовое переименование, приоритет дат, `--dry-run`,
  collision detection, Apple `Keys:CreationDate`.
- CI без Ruby/Cucumber/exiftool.

# ftng-move Specification

## Purpose

Перенос медиафайлов в целевой каталог с опциональной раскладкой RAW/VIDEO.

## Requirements

### Requirement: Move to target

`ftng move [-t/--target TARGET_FOLDER] [FILE...]` SHALL переносить файлы в
существующий каталог; `--target` по умолчанию — текущий каталог. Если файлы
переданы позиционными аргументами, target MUST задаваться через `-t`; stdin
читается только при отсутствии файлов.

#### Scenario: Basic

- **WHEN** `ftng move -t target photo.jpg` передаёт файл аргументом
- **THEN** файл оказывается в `target/photo.jpg`

#### Scenario: Stdin fallback

- **WHEN** `ftng move -t target` не получает файлов, а stdin содержит `photo.jpg`
- **THEN** файл переносится в `target/photo.jpg`

#### Scenario: Piped input ignored

- **WHEN** `ftng move -t target photo.jpg` получает ещё и `other.jpg` на stdin
- **THEN** переносится только `photo.jpg`

### Requirement: Arrange

`--arrange` SHALL раскладывать RAW в `RAW/`, видео в `VIDEO/`, изображения и
аудио — в корень.

#### Scenario: RAW and video
- **WHEN** `a.CR2` и `b.MTS` переданы с `--arrange`
- **THEN** результат — `target/RAW/a.CR2` и `target/VIDEO/b.MTS`

### Requirement: Safe collision policy

Существующий target MUST быть ошибкой без `--force`.

#### Scenario: Collision
- **WHEN** `target/a.jpg` уже существует
- **THEN** без `--force` файл не перезаписывается

### Requirement: Cross-device move

При `EXDEV` команда SHALL копировать файл, сохранять mtime и удалять source
только после успешной записи target.

#### Scenario: SD card
- **WHEN** source и target на разных файловых системах
- **THEN** содержимое и mtime сохраняются, source удаляется

### Requirement: Empty arrange dirs

После batch пустые `RAW/` и `VIDEO/` SHALL удаляться.

#### Scenario: No raw files
- **WHEN** в batch только JPEG
- **THEN** `target/RAW` и `target/VIDEO` не остаются

### Requirement: Dry-run

`--dry-run` MUST не создавать каталоги, не переносить и не удалять файлы.

#### Scenario: Dry run
- **WHEN** `--dry-run` передан с `--arrange`
- **THEN** target paths печатаются, но ни файлы, ни каталоги не меняются

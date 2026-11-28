# Proposal

## Why

После `rename`/`move` нужно приводить `DateTimeOriginal` к дате из имени,
не трогая `CreateDate`, если его изначально не было. phtools делал это через
внешний exiftool-скрипт; ftng должен писать нативно через `etng`.

## What Changes

- `ftng fixdto` читает пути из stdin, берёт дату из стандартного имени.
- Всегда пишет `DateTimeOriginal`; `CreateDate` — только если он уже есть в
  EXIF.
- `-N/--no-run` (alias `--dry-run`) — только план, без записи.
- MTS и другие неподдерживаемые для записи форматы дают явную ошибку, exit 1.
- stdout пустой (sink), диагностика в stderr; ошибки файлов не останавливают batch.

## Capabilities

### New Capabilities

- `ftng-fixdto`: запись DateTimeOriginal из имени.

## Impact

- `crates/ftng-core/src/ops/fixdto.rs`
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

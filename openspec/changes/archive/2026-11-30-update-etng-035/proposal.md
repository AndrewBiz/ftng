# Proposal

## Why

etng 0.35.1 закрыл 9 `Unknown file type`: старые MOV, MP4 `MSNV`/`avc1`,
ORF, AVI, WAV; ORF теперь отдаёт и XMP/IPTC. ftng должен использовать это
без собственных парсеров.

## What Changes

- `etng-core` tag → v0.35.1.
- `gettags` читает 108/108 поддерживаемых файлов корпуса без ошибок.
- Новый релиз ftng 0.8.0.

## Capabilities

### Modified Capabilities

- `ftng-gettags`: legacy containers.

## Impact

- `crates/ftng-core/Cargo.toml`, `Cargo.lock`, README/CHANGELOG.

# ftng-dist Specification

## Purpose

Воспроизводимая сборка релизных архивов.

## Requirements

### Requirement: Dist command

`cargo run -p xtask -- dist` SHALL собирать Linux musl и Windows gnu архивы
с checksums.

#### Scenario: Build artifacts
- **WHEN** команда запущена на Linux с нужными target/tools
- **THEN** в `dist/` появляются `.tar.gz`, `.zip` и `.sha256`

### Requirement: Package contents

Linux archive SHALL содержать `scripts/install-aliases.sh`; Windows archive
SHALL содержать `ftng.exe`.

#### Scenario: Alias installer
- **WHEN** Linux архив распакован
- **THEN** `scripts/install-aliases.sh` доступен

### Requirement: Checksum verification

Каждый архив SHALL иметь `.sha256`, проверяемый `sha256sum -c`.

#### Scenario: Verify
- **WHEN** `sha256sum -c *.sha256` запущен в `dist/`
- **THEN** обе суммы OK

### Requirement: Clean dist

`dist` MUST удалять прежние `ftng-*` артефакты перед упаковкой.

#### Scenario: Rebuild
- **WHEN** dist запущен повторно с новой версией
- **THEN** в `dist/` не остаются архивы и checksums старой версии

# Proposal

## Why

Некоторые системы (Wii, Picasa и др.) сортируют по mtime. После `rename`
нужно выставить `FileModifyDate` из даты в имени, не трогая содержимое файла.

## What Changes

- `ftng fixfmd` читает stdin, берёт дату из полного стандартного имени.
- Устанавливает mtime локально; atime не меняется.
- stdout — исходные пути (filter), `-N/--no-run` (alias `--dry-run`).
- Ошибки отдельных файлов не останавливают batch; exit 1.

## Capabilities

### New Capabilities

- `ftng-fixfmd`: mtime из имени.

## Impact

- `crates/ftng-core/src/ops/fixfmd.rs`
- `crates/ftng-cli/src/main.rs`
- README, docs/contract.md, CHANGELOG.

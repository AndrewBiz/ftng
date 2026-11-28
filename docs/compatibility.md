# Compatibility with phtools and ftools-rs

ftng keeps the useful phtools contract and deliberately fixes a few weak
points from ftools-rs.

## From phtools

- standard name and clean/shift/manual rename modes;
- date-source priority;
- pipe-first commands;
- `VIDEO`/`RAW` arrangement;
- `-N` dry-run for `fixdto`;
- mtime preservation in backup.

## From ftools-rs

- one Rust binary and direct mode (`ftng rename FILE`);
- `--version`/`--help` conventions;
- clean Rust error model.

## Conscious differences

| area | phtools | ftng |
| --- | --- | --- |
| runtime | Ruby + MiniExiftool + exiftool | Rust + etng-core |
| tests | Cucumber | Rust integration tests |
| author | exactly 3 | 3–6 accepted; canonical name preserves input |
| CR2 | unsupported | supported via etng |
| MOV date | QuickTime UTC | Apple `Keys:CreationDate` first |
| MTS failure | phtools may exit 0 | explicit error, exit 1 |
| target collision | may overwrite | error unless `--force` |
| forced tag missing | exit 0, no rename | per-file error, exit 1 |
| gettags classes | MiniExiftool Ruby classes | etng Value-derived classes |
| dry-run | only `fixdto -N` | all mutating commands |
| Apple HEIC | read only | dates can be written by etng |

## Not ported yet

- `phevent`, `phtagset` (unfinished in phtools);
- ID/flag editing commands (parsing/preservation only);
- full Windows path compatibility.

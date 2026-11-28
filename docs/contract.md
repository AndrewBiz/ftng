# ftng contract

Status: bootstrap. This document is authoritative for command behaviour and
naming; changes require an OpenSpec change.

## Standard name

```text
YYYYmmdd-HHMMSS_AAA ORIGINAL.EXT
```

- date/time: creation time resolved by the source priority below;
- author: 3–6 ASCII letters, preserved as entered; phtools-compatible names
  normally use 3;
- original: the original camera basename, without the standard prefix;
- extension: preserved exactly, including case.

Parser also accepts legacy phtools forms:

- `YYYYmmdd-HHMM_AAA name.ext` and shorter date/time forms;
- separators `_`, `-`, space after the author;
- optional `[ID]` and `{FLAGS}` suffix after the author;
- `--clean` removes the standard prefix and the optional header.

Output is always the canonical form.

## Date source priority

Default:

1. `EXIF:DateTimeOriginal`
2. `IPTC:DateCreated` + `IPTC:TimeCreated`
3. `XMP:DateCreated`
4. `EXIF:CreateDate`
5. `XMP:CreateDate`
6. `IPTC:DigitalCreationDate` + `IPTC:DigitalCreationTime`
7. `FileModifyDate`

Apple video exception: `Keys:CreationDate` is preferred over
`QuickTime:CreateDate` because Apple's QuickTime field is often UTC. This is a
conscious change from phtools.

`--tag TAG` forces one tag for `rename`, matching phtools `-t`.

## Commands and pipes

All commands are pipe-friendly. Paths go to stdout, one per line; progress,
warnings and diagnostics go to stderr.

- `ftng ls` — source; scans directories/masks, `-R`, `--range`.
  Results are sorted case-insensitively, hidden files are skipped, duplicate
  paths are removed, and `--supported-types` prints the accepted extensions.
- `ftng rename` — filter; reads paths from stdin or file arguments. Basic
  mode supports `-a`, `--dry-run`, `--force`; it preserves the date from an
  existing standard name and uses the date priority below for camera names.
- `ftng move` — filter; moves paths to target folder.
- `ftng backup` — filter; copies paths to backup folder.
- `ftng fixdto` — sink; writes DTO/CreateDate.
- `ftng fixfmd` — filter; sets mtime.
- `ftng gettags` — sink; prints tags.

Broken pipe (`head`, `less`) is success, not a panic.

## Supported types

Base phtools set:

- images: `jpg`, `jpeg`, `tif`, `tiff`, `png`, `heic`, `orf`, `arw`, `dng`, `cr3`;
- video: `avi`, `mp4`, `mpg`, `mts`, `dv`, `mov`, `mkv`, `m2t`, `m2ts`, `3gp`;
- audio: `wav`.

Conscious extension: `cr2` is supported because `etng` reads and writes Canon
CR2. Use `--types=phtools` for strict phtools compatibility.

## File operations

- `rename`: modes `-a`, `--clean`, `--shift-time`, `--manual-date`,
  `--header`, `--tag`; idempotent; collision is an error unless `--force`.
- `move`: `--arrange` sends video to `VIDEO/`, raw to `RAW/`, normal images and
  audio to the target root; empty `VIDEO`/`RAW` are removed.
- `backup`: creates the backup directory; preserves mtime; no overwrite unless
  `--force`.
- `fixdto`: writes `DateTimeOriginal`; writes `CreateDate` only if it already
  exists; `-N/--no-run` is dry-run.
- `fixfmd`: sets `FileModifyDate` from the name.
- All mutating commands support `--dry-run`.

MTS reading is supported; MTS date writing is not. `fixdto` reports a clear
error and exits non-zero. `phtools` previously hid this failure.

## Exit codes

- `0` — success;
- `1` — one or more per-file errors (processing continues);
- `2` — CLI usage error.

## Compatibility aliases

`ftls`, `ftstd`, `phls`, `phrename`, `phmove`, etc. dispatch to the same
commands through argv0. Their phtools options remain valid; new options are
additive.

## Deliberate non-goals for v0.1

- `phevent` and `phtagset` — unfinished in phtools, not ported.
- H.264 MTS date writing.
- Windows-specific path quirks beyond standard Rust `Path` handling.

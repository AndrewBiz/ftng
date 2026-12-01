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

`--tag TAG` forces one tag for `rename`, matching phtools `-t`; a missing or
non-date tag is a per-file error (exit 1, unlike phtools' exit 0).

## Commands and pipes

All commands are pipe-friendly. Paths go to stdout, one per line; progress,
warnings and diagnostics go to stderr. Runtime diagnostics are prefixed with
the canonical subcommand (`ftng rename:`, `ftng gettags:`, …), including when
the binary is invoked through an argv0 alias.

- `ftng ls` — source; scans directories/masks, `-R`, `--range`.
  Results are sorted case-insensitively, hidden files are skipped, duplicate
  paths are removed, and `--supported-types` prints the accepted extensions.
- `ftng rename` — filter; reads paths from stdin or file arguments.
  Modes: `-a NICK` (standard), `-c/--clean`, `--undo`, `-s/--shift-time SECONDS`,
  `-m/--manual-date YYYYmmdd-HHMMSS -a NICK`; `-H/--header TEXT`,
  `-t/--tag TAG`; `--undo` (alias for clean, ftools `ftstd --undo`
  compatibility); `--dry-run`, `--force`.
- `ftng move` — filter; moves `[FILE...]` or paths from stdin into an existing
  target folder selected by `-t/--target DIR` (default `.`). Positional
  arguments are files, not the target; the old positional-target form is
  removed. `--arrange` sends RAW to `RAW/`, video to `VIDEO/`, images and audio
  to the root; `--dry-run`, `--force`. Unsupported extensions are per-file
  errors. Cross-device moves copy with mtime preservation and remove the source
  only after success.
- `ftng backup` — filter; copies `[FILE...]` or paths from stdin to
  `-b/--backup DIR` (default `./backup`). Backup dir is created recursively.
  Copies preserve mtime/atime; stdout passes through the original source paths.
  `--dry-run`, `--force`; collision is an error without `--force`.
- `ftng fixdto` — sink; accepts `[FILE...]` or reads stdin, takes the date from
  a full standard name, always writes `DateTimeOriginal`, and updates
  `CreateDate` only if it already exists in EXIF. stdout is empty;
  `-N/--no-run` plans without writing. Unsupported write formats (MTS) are
  per-file errors, exit 1.
- `ftng fixfmd` — filter; accepts `[FILE...]` or reads stdin, sets mtime from a
  full standard name in the local timezone. stdout passes the original paths
  through; atime and content are unchanged. `-N/--no-run` (alias `--dry-run`)
  plans only.
- `ftng gettags` — sink; accepts `[FILE...]` or reads stdin and prints a
  phtools-style report of selected tag groups, including `CreationDate` in the
  `CreateDate` group; `--full_dump` prints system fields and all tags.
  Missing/empty values are `NIL`/`EMPTY`; errors are per-file, exit 1.

Broken pipe (`head`, `less`) is success, not a panic.

## Supported types

Base phtools set:

- images: `jpg`, `jpeg`, `tif`, `tiff`, `png`, `heic`, `orf`, `arw`, `dng`, `cr3`;
- video: `avi`, `mp4`, `mpg`, `mts`, `dv`, `mov`, `mkv`, `m2t`, `m2ts`, `3gp`;
- audio: `wav`.

Conscious extension: `cr2` is supported because `etng` reads and writes Canon
CR2. Use `--types=phtools` for strict phtools compatibility.

## File operations

- `rename`: standard mode preserves the date from an existing standard name
  and changes only the author; camera names use the date priority. `--clean`/`--undo`
  restores the original name and strips `--header`; `--shift-time` shifts a
  standard name by seconds; `--manual-date` applies a fixed date-time to
  non-standard names, prepends `--header`, and advances by `--shift-time` per
  renamed file. `--tag` forces one metadata tag. A standard name in manual
  mode is kept unchanged and does not advance the manual clock (phtools
  behaviour). Collision is an error unless `--force`; all modes honour
  `--dry-run`.
- `move`: target must already exist; `--arrange` creates `RAW/`/`VIDEO/` and
  removes them when empty after the batch. Collision is an error unless
  `--force`; `--dry-run` creates/removes nothing. A cross-filesystem move uses
  copy + temp rename and preserves mtime/atime.
- `backup`: creates the backup directory recursively; copies to a temp file,
  preserves mtime/atime, then renames into place. It is a filter: stdout is the
  original input path, not the backup path. Existing backup is an error unless
  `--force`; `--dry-run` creates/copies nothing.
- `fixdto`: native etng write (no exiftool script), atomic; always writes
  `DateTimeOriginal`; writes `CreateDate` only if it was already present in
  EXIF. `-N/--no-run` (alias `--dry-run`) does not touch the file. MTS fails
  explicitly.
- `fixfmd`: sets mtime from the standard name; atime is preserved (phtools set
  it to now). `-N/--no-run` does not touch mtime.
- `gettags`: phtools-style groups/classes, but not a byte-for-byte
  MiniExiftool clone; etng values are rendered as `DateTime`, `String`,
  `Integer`, `Float` or `Rational`. `--full_dump` includes compatibility
  `ExifToolVersion`, system fields and all tags.
- All mutating commands support `--dry-run`.

MTS reading is supported; MTS date writing is not. `fixdto` reports a clear
error and exits non-zero. `phtools` previously hid this failure.

## Exit codes

- `0` — success;
- `1` — one or more per-file errors (processing continues);
- `2` — CLI usage error.

## Compatibility aliases

`ftls`, `ftstd`, `phls`, `phrename`, `phmove`, `phbackup`, `phfixdto`,
`phfixfmd`, `phgettags` dispatch through argv0:

- `ftls`/`phls` → `ls`
- `ftstd`/`phrename` → `rename`
- `phmove` → `move`
- `phbackup` → `backup`
- `phfixdto` → `fixdto`
- `phfixfmd` → `fixfmd`
- `phgettags` → `gettags`

Aliases accept `-v`/`-V`/`--version`; `-h` shows the mapped command help.
`scripts/install-aliases.sh [PATH/TO/ftng]` installs relative symlinks next to
the binary. On Windows the same argv0 dispatch works if `ftng.exe` is invoked
under an alias name; symlink installation is Unix-only.

## Deliberate non-goals for v0.1

- `phevent` and `phtagset` — unfinished in phtools, not ported.
- H.264 MTS date writing.
- Windows-specific path quirks beyond standard Rust `Path` handling.

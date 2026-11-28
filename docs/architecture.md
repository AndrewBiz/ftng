# ftng architecture

```text
ftng-cli
  clap parsing, argv0 aliases, stdout/stderr, exit codes
        |
        v
ftng-core
  contract/naming + date priority + media types
  plan/apply + collision checks + dry-run
  ops/ls, rename, move, backup, fixdto, fixfmd, gettags
        |
        v
etng-core
  native read/write: JPEG, TIFF, CR2, ARW, HEIC, CR3, PNG, MOV, MTS
```

## Boundaries

- `ftng-core` never invokes `exiftool`, `ruby` or shell commands.
- `ftng-cli` contains no metadata logic.
- `etng-core` is pinned to a released tag; bump it in a dedicated change.
- All file mutation goes through a `Plan` first, so `--dry-run` and collision
  checks are the same code path as real execution.

## Planned core modules

```text
src/
  error.rs
  contract/
    author.rs
    dates.rs
    media_type.rs
    name.rs
  metadata.rs      # etng-core adapter
  plan.rs          # operations + conflicts + dry-run
  ops/
    ls.rs
    rename.rs
    move.rs
    backup.rs
    fixdto.rs
    fixfmd.rs
    gettags.rs
```

## Testing

- pure contract tests for names/dates;
- `assert_cmd` + `tempfile` CLI tests;
- fixture files under `tests/fixtures/` with provenance;
- phtools is a development oracle only; never a runtime or CI dependency.

## Dependency policy

- No Ruby, Cucumber or MiniExiftool.
- No required external exiftool.
- `etng-core` is the only metadata backend.

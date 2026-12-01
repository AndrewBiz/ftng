# ftng

**Keep media files in order — Rust workflow for photo/video collections.**

`ftng` — новое поколение `phtools`/`ftools`: pipe-friendly команды для
сортировки, переименования и починки дат в медиафайлах. Метаданные читает и
пишет [`etng`](https://github.com/AndrewBiz/etng); Ruby, Cucumber и
обязательный exiftool не нужны.

Статус: **0.11.0, все семь команд, argv0-алиасы и `--undo`**.
отдельными OpenSpec-изменениями.

## Идея

```bash
ftng ls -R ~/SDCard1 ~/SDCard2 | ftng rename -a anb | ftng move -a -t ~/assets
```

Контракт имени:

```text
YYYYmmdd-HHMMSS_AAA ORIGINAL.EXT
```

- `YYYYmmdd-HHMMSS` — дата/время создания;
- `AAA` — авторский ник;
- `ORIGINAL.EXT` — исходное имя файла.

Подробности: [`docs/contract.md`](docs/contract.md).

## Установка

```bash
curl -LO https://github.com/AndrewBiz/ftng/releases/download/v0.11.0/ftng-0.11.0-x86_64-unknown-linux-musl.tar.gz
tar xzf ftng-0.11.0-x86_64-unknown-linux-musl.tar.gz
install -m755 ftng-0.11.0-x86_64-unknown-linux-musl/ftng ~/.local/bin/ftng
```

Windows x64:

```powershell
curl -LO https://github.com/AndrewBiz/ftng/releases/download/v0.11.0/ftng-0.11.0-x86_64-pc-windows-gnu.zip
Expand-Archive ftng-0.11.0-x86_64-pc-windows-gnu.zip -DestinationPath .
.\ftng-0.11.0-x86_64-pc-windows-gnu\ftng.exe --version
```

Нужен Windows 10/11 (UCRT).

Или из исходников:

```bash
cargo build --release
./target/release/ftng --help

# Windows x64 из Linux (mingw-w64)
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## Команды

- `ftng ls` — список поддерживаемых файлов (`-R`, `--range`, `--supported-types`);
- `ftng rename` — `-a`, `--clean`, `--undo`, `--shift-time`, `--manual-date`,
  `--header`, `--tag`, `--dry-run`, `--force`;
- `ftng move` — перенос `[FILE...]` или stdin в `-t/--target`, `-a/--arrange`
  в `VIDEO`/`RAW`, `--dry-run`, `--force`;
- `ftng backup` — копия с `-b/--backup`, сохранением mtime, `--dry-run`, `--force`;
- `ftng fixdto` — `DateTimeOriginal`/существующий `CreateDate` из имени, `-N/--no-run`;
- `ftng fixfmd` — mtime из имени, passthrough, `-N/--no-run`;
- `ftng gettags` — phtools-style теги, `--full_dump`.

Алиасы `ftls`, `ftstd`, `phls`, `phrename`, `phmove`, `phbackup`,
`phfixdto`, `phfixfmd`, `phgettags` ставятся symlink-ами:

```bash
scripts/install-aliases.sh ~/.local/bin/ftng
```

## Разработка

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xtask -- dist
```

`xtask dist` собирает Linux musl и Windows gnu архивы, делает strip и кладёт
`.tar.gz`, `.zip` и `.sha256` в `dist/`. Нужны Linux-хост, mingw-w64, `tar`,
`zip`, `sha256sum`.

Пуш тега `v*` запускает `.github/workflows/release.yml`: проверяет версию,
собирает ассеты, проверяет checksums и публикует GitHub Release.

Изменения — только через OpenSpec:

```bash
openspec new change <name>
openspec validate <name> --strict
openspec archive <name> -y
```

## Версионирование

До 1.0 CLI считается контрактом: новые команды, флаги и alias поднимают
минорную версию, исправления — патч. Правило и release checklist:
[docs/versioning.md](docs/versioning.md).

## Лицензия

MIT. См. [LICENSE](LICENSE).

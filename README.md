# ftng

**Keep media files in order — Rust workflow for photo/video collections.**

`ftng` — новое поколение `phtools`/`ftools`: pipe-friendly команды для
сортировки, переименования и починки дат в медиафайлах. Метаданные читает и
пишет [`etng`](https://github.com/AndrewBiz/etng); Ruby, Cucumber и
обязательный exiftool не нужны.

Статус: **bootstrap / 0.1.0** — каркас проекта, CLI и контракт. Команды
подключаются отдельными OpenSpec-изменениями.

## Идея

```bash
ftng ls -R ~/SDCard1 ~/SDCard2 | ftng rename -a anb | ftng move -a ~/assets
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

Пока доступна сборка из исходников:

```bash
cargo build --release
./target/release/ftng --help
```

## Команды (план)

- `ftng ls` — список поддерживаемых файлов;
- `ftng rename` — стандартное имя, clean/shift/manual;
- `ftng move` — перенос с `VIDEO`/`RAW`;
- `ftng backup` — копия с сохранением mtime;
- `ftng fixdto` — даты из имени в EXIF;
- `ftng fixfmd` — mtime из имени;
- `ftng gettags` — теги файла.

Алиасы `ftls`, `ftstd`, `phls`, `phrename` и т.д. появятся в change
`add-cli-compat`.

## Разработка

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Изменения — только через OpenSpec:

```bash
openspec new change <name>
openspec validate <name> --strict
openspec archive <name> -y
```

## Лицензия

MIT. См. [LICENSE](LICENSE).

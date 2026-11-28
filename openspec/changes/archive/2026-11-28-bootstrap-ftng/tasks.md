# Tasks

## 1. Workspace

- [x] 1.1 Создать `Cargo.toml` workspace, `ftng-core`, `ftng-cli`
- [x] 1.2 Подключить `etng-core` v0.28.1
- [x] 1.3 Добавить `rust-toolchain.toml`, `.gitignore`, MIT LICENSE
- [x] 1.4 Проверить `cargo check`, `cargo test`, version/help

## 2. Contract and docs

- [x] 2.1 `docs/contract.md`
- [x] 2.2 `docs/compatibility.md`
- [x] 2.3 `docs/architecture.md`
- [x] 2.4 README со статусом bootstrap

## 3. CLI skeleton

- [x] 3.1 clap-команды `ls`, `rename`, `move`, `backup`, `fixdto`, `fixfmd`, `gettags`
- [x] 3.2 `--version` и `--help`
- [x] 3.3 Явная ошибка «not implemented yet» для команд

## 4. CI and OpenSpec

- [x] 4.1 GitHub Actions: fmt, clippy, tests
- [x] 4.2 `openspec validate bootstrap-ftng --strict`
- [x] 4.3 Создать GitHub и GitVerse remotes, push
- [x] 4.4 Проверить CI на GitHub (run 46117957029)

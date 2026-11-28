# Design

## D1. Toolchain

Host: Arch Linux; target `x86_64-pc-windows-gnu`; cross-linker
`x86_64-w64-mingw32-gcc` (mingw-w64). Build command:

```bash
cargo build --release --target x86_64-pc-windows-gnu
x86_64-w64-mingw32-strip target/x86_64-pc-windows-gnu/release/ftng.exe
```

## D2. Dependency

`etng-core = v0.28.2`; в 0.28.2 `system_fields` использует Unix API только под
`cfg(unix)`, а на Windows берёт creation time/readonly fallback.

## D3. Package

ZIP `ftng-<version>-x86_64-pc-windows-gnu.zip` с каталогом того же имени:
`ftng.exe`, `README.md`, `LICENSE`. Рядом `.sha256`. Windows 10+ (UCRT).

## D4. Verification

- `file` и `objdump -p` подтверждают PE32+ x86-64 и импорты;
- при наличии Wine — запуск `ftng.exe --version` и `ls` на temp-каталоге;
- SHA-256 скачанного ZIP сверяется с опубликованным.

## Risks

- Бинарь собран mingw, не MSVC; UCRT входит в Windows 10/11.
- Кросс-сборка не запускает Windows CI; регрессии ловятся отдельной
  проверкой/ручным запуском.

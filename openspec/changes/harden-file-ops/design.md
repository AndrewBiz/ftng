# Design

## D1. stdin

`BufRead::lines()` удаляет `\n`; дополнительно срезается только завершающий
`\r`. Пробелы в начале/конце имени файла значимы и сохраняются. Пустые строки
пропускаются.

## D2. Temp names

Имя `.ftng-tmp-<pid>-<counter>` не зависит от target basename; это исключает
превышение лимита компонента при длинных именах. Файл создаётся в каталоге
target, поэтому rename атомарен.

## D3. Collision

Duplicate basename в одном batch обрабатывается последовательно: первый файл
перемещается, второй получает `TargetExists` и остаётся на месте; exit 1.

## D4. Tests

- path с ведущим пробелом через stdin;
- Unicode + 180-char stem backup;
- duplicate basename move;
- Windows CI `cargo test --workspace --no-run`.

## Risks

- Имя из одних пробелов теперь считается путём; это осознанно.
- Sequence temp-файлов не переживает crash; при ошибке файл удаляется.

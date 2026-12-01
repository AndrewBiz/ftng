# Design

## Context

См. `proposal.md — Why`. `run_rename` уже имеет `files: Vec<PathBuf>` и при
непустом списке не читает stdin; остальные команды используют
`read_stdin_paths` безусловно. `MoveArgs.target` сейчас позиционный, поэтому
добавление `files` без изменения синтаксиса сделало бы `ftng move file.jpg`
неоднозначным (target или файл).

## Goals / Non-Goals

**Goals:**

- Один resolver путей: непустые аргументы → файлы; иначе stdin.
- Одинаковое поведение для `rename`, `move`, `backup`, `fixdto`, `fixfmd`,
  `gettags`.
- Явный breaking-контракт `move`: target только через `-t/--target`.

**Non-Goals:**

- Не менять `ls`.
- Не добавлять параллельное выполнение или `--jobs`; пользователь может
  запускать несколько процессов сам.
- Не менять формат stdout, exit codes и broken-pipe.

## Decisions

1. **Общий `read_paths(files, operation)`.** Если `files` непуст, возвращает
   их без обращения к stdin. Иначе вызывает `read_stdin_paths(operation)`.
   `rename` переводится на этот helper; его текущая логика чтения stdin
   сохраняется в helper без trim (снимается только `\r`).

2. **`MoveArgs`:** `files: Vec<PathBuf>` — позиционные аргументы; `target:
   Option<PathBuf>` с `#[arg(short = 't', long)]`. `run_move` берёт
   `target.unwrap_or(".")` и `read_paths(args.files, "move")`. Старый
   `ftng move TARGET` теперь означает файл `TARGET` и, если target не задан,
   переносит его в текущий каталог; это осознанный breaking-change.

3. **Остальные структуры:** `GettagsArgs`, `FixdtoArgs`, `FixfmdArgs`,
   `BackupArgs` получают `files: Vec<PathBuf>` с `value_name = "FILE"`.
   `rename` уже имеет такое поле; менять CLI-синтаксис не нужно.

4. **Help и документация:** описания аргументов говорят «Files to process. If
   empty, paths are read from stdin.»; `docs/contract.md` фиксирует
   `move -t` и общее правило приоритета.

5. **Тесты:** для каждой команды — direct-аргумент и проверка, что поданный
   одновременно stdin игнорируется. Для `move` отдельно проверяется
   `-t target file` и падение/неверная трактовка старого позиционного target.

## Risks / Trade-offs

- [Ломается `ftng move TARGET`] → Осознанно: команда используется редко;
  CHANGELOG и help явно указывают `-t/--target`.
- [Прямые аргументы могут содержать пробелы] → `PathBuf` из argv, без split;
  stdin-пути по-прежнему сохраняют пробелы.
- [Пустой stdin + терминал] → `read_stdin_paths` возвращает ошибку, как сейчас;
  прямой список файлов её не вызывает.

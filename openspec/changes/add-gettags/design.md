# Design

## D1. Формат

Повторяем структуру `phgettags`:

```text
******** FILE <path> ********
FileModifyDate             <value>
<Group>
  <Tag>                      (<Class>) <value>
```

Группы/порядок — phtools `TAGS_SUPPORTED`; отсутствующий тег печатается
`NIL`, пустое значение — `EMPTY`.

## D2. Full dump

Системные поля (`ExifToolVersion`, `FileName`, `FileSize`, mtime/atime/ctime,
permissions, FileType/Extension, MIME) + все теги из `FileReport`, без
повторов по имени. `ExifToolVersion` — compatibility-версия etng.

## D3. Классы

etng `Value` мапится в `String`, `Integer`, `Float`, `Rational`; известные
даты печатаются как `DateTime`. Это phtools-style, но не побайтовый clone
MiniExiftool-классов.

## D4. Поток

Sink: только stdout; ошибки чтения — per-file stderr. Batch продолжается,
итог exit 1. Broken pipe — успех.

## Risks

- Значения и группы не побайтово совпадают с MiniExiftool: etng не имеет
  Ruby-классов и части Composite-тегов.
- `--full_dump` не печатает `SourceFile`; путь виден в заголовке.

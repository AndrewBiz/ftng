# Design

## D1. Дата

`ParsedName::parse(stem)?.datetime()` — требуется полная дата и время. Имя без
стандартного префикса — `wrong date-time-in-the-name`, файл не меняется.

## D2. CreateDate

Перед записью читается `FileReport`; `CreateDate` обновляется только если тег
уже есть в `ExifIFD`/`IFD0`/EXIF. Отсутствующий `CreateDate` не создаётся.
`DateTimeOriginal` пишется всегда.

## D3. Запись

`etng_core::write::write(path, updates)` — нативный writer, без exiftool
fallback. Ошибка формата (MTS и т.п.) возвращается как per-file error; exit 1.
Запись атомарная внутри etng (temp + rename).

## D4. No-run

`-N/--no-run` (alias `--dry-run`) проходит чтение и планирование, печатает
`would set ...`, но не вызывает writer.

## D5. Поток

Sink: stdout пустой; прогресс/ошибки в stderr. Batch продолжается после
ошибки; итог — exit 1. phtools-скрипт `exif_tagger_dto.txt` не создаётся —
это осознанное отличие.

## Risks

- `CreateDate`, присутствующий только в XMP, не считается существующим EXIF
  и не обновляется.
- Форматы записи ограничены возможностями etng; MTS — явная ошибка.

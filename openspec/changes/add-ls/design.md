# Design

## D1. Arguments

`ftng ls [DIR_OR_FILEMASK...]`: существующие каталоги становятся roots,
остальные значения — glob-маски. Пустой список = `.` и `*.*`.

## D2. Glob

`glob` с case-insensitive, recursive `**/`; фильтр `is_file`, supported
extension, hidden-компоненты и `--range`. Результаты сортируются по
lowercase-пути и дедуплицируются.

## D3. Range

`START..END` сравнивается с последними `max(len(START), len(END))` символами
clean basename (original для стандартного имени). Числовые границы с
`START > END` дают пустой результат; невалидный синтаксис — ошибку.

## D4. Supported types

Типы берутся из `media_type`: phtools image/raw/video/audio + CR2.
`--supported-types` печатает список по одному расширению на строку.

## D5. Output

Только пути, по одному на строку, `BufWriter`. `BrokenPipe` — успешное
завершение; прочие I/O-ошибки — ошибка команды.

# Design

## D1. Дата

`ParsedName::parse(stem)?.datetime()`; полное время обязательно. Дата
интерпретируется в локальной зоне через `Local.from_local_datetime`. DST
ambiguous — берётся первый вариант; nonexistent — ошибка.

## D2. Запись

`File::set_modified` на открытом write-хендле. Содержимое и atime не
меняются. phtools использовал `File.utime(Time.now, date, file)`, то есть
перезаписывал atime; это осознанное отличие.

## D3. Поток

Filter: stdout — исходный путь, чтобы `fixfmd | next` работал. `-N/--no-run`
проходит разбор и печатает путь, но не вызывает `set_modified`.

## D4. Ошибки

Нестандартное имя — `wrong date-time-in-the-name`; per-file error, batch
продолжается, итог exit 1. Несуществующий файл/нет прав — IO error.

## Risks

- mtime округляется до секунд, как в имени.
- Локальная зона на Windows/Unix может отличаться от зоны съёмки; это
  соответствует phtools-контракту.

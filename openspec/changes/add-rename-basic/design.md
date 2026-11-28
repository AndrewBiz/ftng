# Design

## D1. Дата

`resolve` идёт по приоритету: EXIF DTO → IPTC DateCreated+TimeCreated →
XMP DateCreated → EXIF CreateDate → XMP CreateDate → IPTC DigitalCreation →
Apple `Keys:CreationDate` → QuickTime CreateDate → FileModifyDate.
`FileModifyDate` дополнительно берётся из `fs::metadata`, если etng не отдал
системное поле (например, пустой/неизвестный файл).

## D2. Стандартное имя

Если basename уже имеет полные date/time и author, дата и original берутся
из имени, автор заменяется на `-a`; метаданные не читаются. Это делает
повторный `rename -a` идемпотентным и позволяет менять автора без `--clean`.

## D3. Операция

Target = тот же каталог, standard stem + исходное расширение (регистр
сохраняется). При существующем target без `--force` — ошибка. `--dry-run`
проходит весь путь и печатает target, не меняя диск.

## D4. CLI

Нет FILE — читаем stdin (ошибка, если stdin является TTY). Ошибки отдельных
файлов не останавливают batch; в конце exit 1. Broken pipe — успех.

## Risks

- `FileModifyDate` — локальное время; часовой пояс не нормализуется, как в
  phtools.
- `--force` удаляет существующий target перед rename; это осознанно
  документировано.
- `--tag`, `--clean`, `--shift-time`, `--manual-date` — следующие changes.

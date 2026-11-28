# Design

## D1. Pin

Обновление etng-core до v0.30.0; API `Value` расширен вариантом `Array`.

## D2. Rendering

`class_name` возвращает `Array`; `tag_value` использует `display()` (join
через `, `). Print conversion для массивов etng не выставляет.

## Risks

- phtools показывает `(Array)` со скобками; ftng — без скобок (`night, city`);
  это формат, не потеря данных.

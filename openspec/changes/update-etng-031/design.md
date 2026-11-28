# Design

## D1. One source

GPS-поля приходят из etng (`GPS` group) и `Composite:GPSPosition`. Fallback
удалён, чтобы не маскировать регрессии и не расходиться с etng.

## Risks

- Старые etng (<0.31) не дадут MOV GPS; ftng пиниится на v0.31.0 и собирается
  только с ним.

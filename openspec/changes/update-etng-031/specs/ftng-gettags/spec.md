# ftng-gettags Delta

## ADDED Requirements

### Requirement: Native MOV GPS

`gettags` SHALL показывать GPS-поля MOV из нативных тегов etng.

#### Scenario: MOV with GPS
- **WHEN** etng отдаёт `GPS:GPSLatitude` и `GPS:GPSPosition`
- **THEN** `GpsCreated` содержит значения, без ручного разбора
  `GPSCoordinates`

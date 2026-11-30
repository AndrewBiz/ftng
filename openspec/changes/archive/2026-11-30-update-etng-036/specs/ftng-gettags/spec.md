# ftng-gettags Delta

## ADDED Requirements

### Requirement: MP4 user-data GPS

`gettags` SHALL показывать GPS из MP4 `moov/udta/©xyz`.

#### Scenario: Samsung MP4
- **WHEN** файл содержит `©xyz +12.9408+100.8843/`
- **THEN** `GpsCreated` содержит `12 56 26.8800 N, 100 53 3.4800 E`.

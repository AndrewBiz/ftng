# ftng-gettags Delta

## ADDED Requirements

### Requirement: phtools GPS formatting

`gettags` SHALL выводить GPS в формате phtools.

#### Scenario: JPEG GPS
- **WHEN** файл содержит `GPSLatitude=50 deg 50' 7.73"` и ref `North`
- **THEN** строка содержит `50 50 7.7300 N`, высота — `12.1 m Above Sea Level`.

### Requirement: DateCreated composite

При наличии `DateCreated` и `TimeCreated` SHALL выводиться composite.

#### Scenario: IPTC date and time
- **WHEN** `DateCreated=2017:11:25`, `TimeCreated=17:02:15+00:00`
- **THEN** `DateCreated` = `2017:11:25 17:02:15+00:00`.

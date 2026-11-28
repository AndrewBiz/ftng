# ftng-gettags Delta

## ADDED Requirements

### Requirement: MTS altitude

`gettags` SHALL показывать `GPSAltitude`/`GPSAltitudeRef` для MTS, если
etng-core их прочитал.

#### Scenario: MTS
- **WHEN** MTS содержит MDPM 0xb9/0xba
- **THEN** `GPSAltitude` не NIL, ref = `Below Sea Level`

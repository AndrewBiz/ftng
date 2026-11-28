# ftng-gettags Delta

## ADDED Requirements

### Requirement: GPS group for video

`gettags` MUST заполнять группу `GpsCreated` из `GPSCoordinates`, если
индивидуальные GPS-теги отсутствуют.

#### Scenario: MOV
- **WHEN** MOV содержит только `GPSCoordinates`
- **THEN** `GPSPosition`, `GPSLatitude`, `GPSLongitude` и `GPSAltitude` не NIL

#### Scenario: MTS
- **WHEN** MTS содержит GPSLatitude/GPSLongitude без GPSPosition
- **THEN** `GPSPosition` синтезируется из них

### Requirement: Printable bytes

`gettags` SHALL печатать UTF-8 `Value::Bytes` текстом, если значение не
содержит управляющих символов.

#### Scenario: Keywords
- **WHEN** IPTC Keywords хранится как UTF-8 bytes
- **THEN** выводится текст, а не `(Binary data …)`

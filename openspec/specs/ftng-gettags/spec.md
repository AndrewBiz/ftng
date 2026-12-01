# ftng-gettags Specification

## Purpose

Вывод тегов файла в phtools-style отчёте.

## Requirements

### Requirement: Default report

`ftng gettags` SHALL печатать выбранные phtools-группы и теги.

#### Scenario: Photo
- **WHEN** JPEG передан в `gettags`
- **THEN** stdout содержит `******** FILE`, `FileModifyDate` и группы
  `DateTimeOriginal`, `CreateDate`, `Keywords`, `GpsCreated`

### Requirement: NIL and EMPTY

Отсутствующий тег SHALL печататься как `NIL`, пустое значение — `EMPTY`.

#### Scenario: Missing tag
- **WHEN** у файла нет `City`
- **THEN** строка `City` содержит `NIL`

### Requirement: Full dump

`--full_dump` SHALL печатать системные поля и все теги файла.

#### Scenario: Full
- **WHEN** передан `--full_dump`
- **THEN** stdout содержит `ExifToolVersion`, `FileSize`, `FileType`,
  `MIMEType` и теги метаданных

### Requirement: Sink

stdout SHALL содержать только отчёт; ошибки — в stderr; exit 1 при ошибках.

#### Scenario: Broken file
- **WHEN** передан пустой/нечитаемый файл
- **THEN** stderr содержит ошибку, batch завершается exit 1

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

### Requirement: MTS altitude

`gettags` SHALL показывать `GPSAltitude`/`GPSAltitudeRef` для MTS, если
etng-core их прочитал.

#### Scenario: MTS
- **WHEN** MTS содержит MDPM 0xb9/0xba
- **THEN** `GPSAltitude` не NIL, ref = `Below Sea Level`

### Requirement: Array class

`gettags` SHALL печатать `(Array)` для многозначных тегов etng.

#### Scenario: Keywords
- **WHEN** etng отдаёт `Keywords` как массив из двух значений
- **THEN** строка содержит `(Array)` и значения через `, `

### Requirement: Native MOV GPS

`gettags` SHALL показывать GPS-поля MOV из нативных тегов etng.

#### Scenario: MOV with GPS
- **WHEN** etng отдаёт `GPS:GPSLatitude` и `GPS:GPSPosition`
- **THEN** `GpsCreated` содержит значения, без ручного разбора
  `GPSCoordinates`

### Requirement: Legacy containers

`gettags` SHALL читать старые QuickTime, ORF, AVI и WAV через etng.

#### Scenario: Old MOV
- **WHEN** на вход подан MOV без `ftyp`
- **THEN** `gettags` показывает `CreateDate`/`ModifyDate`, без `Unknown file type`.

#### Scenario: ORF
- **WHEN** на вход подан ORF
- **THEN** доступны EXIF, XMP/IPTC `Keywords`, `By-line`, `City`.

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

### Requirement: MP4 user-data GPS

`gettags` SHALL показывать GPS из MP4 `moov/udta/©xyz`.

#### Scenario: Samsung MP4
- **WHEN** файл содержит `©xyz +12.9408+100.8843/`
- **THEN** `GpsCreated` содержит `12 56 26.8800 N, 100 53 3.4800 E`

### Requirement: Native Canon CR3 metadata

`gettags --full_dump` SHALL выводить нативные Canon CR3-теги из `etng-core`
без делегирования exiftool.

#### Scenario: Canon EOS R6 CR3
- **WHEN** выполнен `ftng gettags --full_dump canon-r6.cr3`
- **THEN** вывод содержит `FocusDistanceUpper`, `FocusDistanceLower` и `DOF`
- **AND** в stderr нет сообщения о fallback на exiftool

### Requirement: CreationDate tag

Стандартный отчёт `ftng gettags` SHALL печатать тег `CreationDate` в группе
`CreateDate`, если etng прочитал его из файла.

#### Scenario: Apple MOV

- **WHEN** MOV содержит `Keys:CreationDate = 2016:12:06 20:41:46+03:00`
- **THEN** в группе `CreateDate` есть строка `CreationDate` с этим значением

#### Scenario: Missing tag

- **WHEN** у файла нет `CreationDate`
- **THEN** строка `CreationDate` содержит `NIL`

#### Scenario: Full dump unchanged

- **WHEN** передан `--full_dump`
- **THEN** `CreationDate` по-прежнему выводится из полного набора тегов

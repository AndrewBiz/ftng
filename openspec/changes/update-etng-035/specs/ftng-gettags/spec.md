# ftng-gettags Delta

## ADDED Requirements

### Requirement: Legacy containers

`gettags` SHALL читать старые QuickTime, ORF, AVI и WAV через etng.

#### Scenario: Old MOV
- **WHEN** на вход подан MOV без `ftyp`
- **THEN** `gettags` показывает `CreateDate`/`ModifyDate`, без `Unknown file type`.

#### Scenario: ORF
- **WHEN** на вход подан ORF
- **THEN** доступны EXIF, XMP/IPTC `Keywords`, `By-line`, `City`.

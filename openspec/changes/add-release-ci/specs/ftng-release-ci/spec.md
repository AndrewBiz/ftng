# ftng-release-ci Specification

## Purpose

Автоматическая публикация релизов ftng по тегу.

## ADDED Requirements

### Requirement: Tag trigger

Workflow SHALL запускаться на push тега `v*`.

#### Scenario: Tag push
- **WHEN** запушен тег `v0.4.0`
- **THEN** workflow собирает релизные артефакты

### Requirement: Version guard

Workflow MUST проверять, что тег совпадает с workspace version.

#### Scenario: Mismatch
- **WHEN** тег `v0.4.1`, а версия `0.4.0`
- **THEN** job завершается ошибкой до публикации

### Requirement: Assets

Workflow SHALL публиковать `.tar.gz`, `.zip` и оба `.sha256`.

#### Scenario: Publish
- **WHEN** сборка успешна
- **THEN** GitHub Release содержит четыре ассета и checksums проверены

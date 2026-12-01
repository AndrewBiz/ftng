# Token cost: add-gettags-creationdate

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-12-01-add-gettags-creationdate`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-12-01T23:22:18+03:00 → 2026-12-01T23:23:27+03:00
- Source: `usage-calls`
- Git at start: `53d020e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 12 710**  
uncached input: 8 579 · cache read: 5 360 384 · cache write: 0 · output: 4 131

- Raw processed tokens (включая cache read): 5 373 094
- Reasoning tokens (входит в output): 550
- API calls: 15
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `usage-calls` plugin за окно change; auxiliary-вызовы включены, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `aux:approval`: 460 raw tokens, 1 calls
- `main (usage-calls)`: 5 372 634 raw tokens, 14 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 23 строк, 1 требований, 3 сценариев

## Git

- Range: `53d020e..53d020e`
- no changes
- Files: 0

## Warnings

- measured from usage-calls plugin; includes main and auxiliary calls
- baseline delta is present as a cross-check; usage-calls is the reported total
- agent.log is present as a cross-check

## Method

Per-call `usage-calls` plugin rows inside the change window; `cost` excludes cache reads, `raw` includes them, and auxiliary calls are included.

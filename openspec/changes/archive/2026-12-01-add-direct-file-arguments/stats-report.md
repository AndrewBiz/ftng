# Token cost: add-direct-file-arguments

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-12-01-add-direct-file-arguments`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-12-01T23:16:47+03:00 → 2026-12-01T23:20:11+03:00
- Source: `usage-calls`
- Git at start: `9c0790b`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 49 878**  
uncached input: 35 757 · cache read: 11 422 336 · cache write: 0 · output: 14 121

- Raw processed tokens (включая cache read): 11 472 214
- Reasoning tokens (входит в output): 4 260
- API calls: 36
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `usage-calls` plugin за окно change; auxiliary-вызовы включены, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `aux:approval`: 1 601 raw tokens, 4 calls
- `main (usage-calls)`: 11 470 613 raw tokens, 32 calls

## Artifacts

- Tasks: 9 done / 0 open
- Specs: specs/ftng-cli-input/spec.md: 38 строк, 2 требований, 4 сценариев; specs/ftng-move/spec.md: 25 строк, 1 требований, 3 сценариев

## Git

- Range: `9c0790b..9c0790b`
- no changes
- Files: 0

## Warnings

- measured from usage-calls plugin; includes main and auxiliary calls
- baseline delta is present as a cross-check; usage-calls is the reported total
- agent.log is present as a cross-check

## Method

Per-call `usage-calls` plugin rows inside the change window; `cost` excludes cache reads, `raw` includes them, and auxiliary calls are included.

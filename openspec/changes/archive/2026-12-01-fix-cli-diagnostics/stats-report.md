# Token cost: fix-cli-diagnostics

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-12-01-fix-cli-diagnostics`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-12-01T23:08:30+03:00 → 2026-12-01T23:12:41+03:00
- Source: `usage-calls`
- Git at start: `a8ef870`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 62 437**  
uncached input: 47 360 · cache read: 15 809 920 · cache write: 0 · output: 15 077

- Raw processed tokens (включая cache read): 15 872 357
- Reasoning tokens (входит в output): 3 450
- API calls: 51
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `usage-calls` plugin за окно change; auxiliary-вызовы включены, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (usage-calls)`: 15 872 357 raw tokens, 51 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-cli-diagnostics/spec.md: 32 строк, 1 требований, 4 сценариев

## Git

- Range: `a8ef870..a8ef870`
- no changes
- Files: 0

## Warnings

- measured from usage-calls plugin; includes main and auxiliary calls
- baseline delta is present as a cross-check; usage-calls is the reported total
- agent.log is present as a cross-check

## Method

Per-call `usage-calls` plugin rows inside the change window; `cost` excludes cache reads, `raw` includes them, and auxiliary calls are included.

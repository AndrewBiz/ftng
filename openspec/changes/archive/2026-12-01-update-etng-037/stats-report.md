# Token cost: update-etng-037

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-12-01-update-etng-037`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-12-01T21:54:10+03:00 → 2026-12-01T21:56:11+03:00
- Source: `usage-calls`
- Git at start: `b13853a`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 22 834**  
uncached input: 17 371 · cache read: 8 500 352 · cache write: 0 · output: 5 463

- Raw processed tokens (включая cache read): 8 523 186
- Reasoning tokens (входит в output): 2 035
- API calls: 21
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `usage-calls` plugin за окно change; auxiliary-вызовы включены, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (usage-calls)`: 8 523 186 raw tokens, 21 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 14 строк, 1 требований, 1 сценариев

## Git

- Range: `b13853a..b13853a`
- no changes
- Files: 0

## Warnings

- measured from usage-calls plugin; includes main and auxiliary calls
- baseline delta is present as a cross-check; usage-calls is the reported total
- agent.log is present as a cross-check

## Method

Per-call `usage-calls` plugin rows inside the change window; `cost` excludes cache reads, `raw` includes them, and auxiliary calls are included.

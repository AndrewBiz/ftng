# Token cost: 2026-11-30-update-etng-035

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-30-update-etng-035`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T01:14:05+03:00 → 2026-11-30T01:16:26+03:00
- Source: `agent.log`
- Git at start: `1fcb998`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 11 272**  
uncached input: 7 355 · cache read: 3 608 320 · cache write: 0 · output: 3 917

- Raw processed tokens (включая cache read): 3 619 592
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 619 592 raw tokens, 9 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 15 строк, 1 требований, 2 сценариев

## Git

- Range: `1fcb998..988c055`
- 8 files changed, 17 insertions(+), 5 deletions(-)
- Files: 8

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

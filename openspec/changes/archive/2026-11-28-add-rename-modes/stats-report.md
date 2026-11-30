# Token cost: 2026-11-28-add-rename-modes

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-rename-modes`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T11:21:04+03:00
- Source: `agent.log`
- Git at start: `3d2ddd2`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 766 100**  
uncached input: 621 537 · cache read: 95 368 192 · cache write: 0 · output: 144 563

- Raw processed tokens (включая cache read): 96 134 292
- Reasoning tokens (входит в output): 0
- API calls: 255
- Cache share of prompt: 99.4%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 96 134 292 raw tokens, 255 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-rename-modes/spec.md: 47 строк, 4 требований, 5 сценариев

## Git

- Range: `3d2ddd2..1f45764`
- 6 files changed, 49 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

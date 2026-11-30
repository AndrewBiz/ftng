# Token cost: 2026-11-28-add-fixdto

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-fixdto`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T16:22:23+03:00
- Source: `agent.log`
- Git at start: `1375c50`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 701 144**  
uncached input: 1 433 865 · cache read: 158 441 216 · cache write: 0 · output: 267 279

- Raw processed tokens (включая cache read): 160 142 360
- Reasoning tokens (входит в output): 0
- API calls: 466
- Cache share of prompt: 99.1%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 160 142 360 raw tokens, 466 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-fixdto/spec.md: 51 строк, 5 требований, 6 сценариев

## Git

- Range: `1375c50..45411f5`
- 6 files changed, 53 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

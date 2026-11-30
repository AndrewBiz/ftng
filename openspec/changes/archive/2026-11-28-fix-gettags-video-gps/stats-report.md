# Token cost: 2026-11-28-fix-gettags-video-gps

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-fix-gettags-video-gps`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T21:35:59+03:00 → 2026-11-28T21:37:42+03:00
- Source: `agent.log`
- Git at start: `e8fa9fe`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 8 329**  
uncached input: 5 892 · cache read: 2 354 176 · cache write: 0 · output: 2 437

- Raw processed tokens (включая cache read): 2 362 505
- Reasoning tokens (входит в output): 0
- API calls: 8
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 362 505 raw tokens, 8 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 25 строк, 2 требований, 3 сценариев

## Git

- Range: `e8fa9fe..f1025a6`
- 6 files changed, 24 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

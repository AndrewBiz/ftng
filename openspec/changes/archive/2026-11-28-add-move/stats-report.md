# Token cost: 2026-11-28-add-move

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-move`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T13:45:56+03:00
- Source: `agent.log`
- Git at start: `d8443cc`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 231 796**  
uncached input: 1 007 635 · cache read: 133 465 856 · cache write: 0 · output: 224 161

- Raw processed tokens (включая cache read): 134 697 652
- Reasoning tokens (входит в output): 0
- API calls: 397
- Cache share of prompt: 99.3%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 134 697 652 raw tokens, 397 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/ftng-move/spec.md: 58 строк, 6 требований, 6 сценариев

## Git

- Range: `d8443cc..6047617`
- 6 files changed, 60 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

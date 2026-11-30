# Token cost: 2026-11-28-add-windows-build

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-windows-build`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T13:06:35+03:00 → 2026-11-28T13:09:16+03:00
- Source: `agent.log`
- Git at start: `f9c331a`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 7 863**  
uncached input: 5 505 · cache read: 1 956 224 · cache write: 0 · output: 2 358

- Raw processed tokens (включая cache read): 1 964 087
- Reasoning tokens (входит в output): 0
- API calls: 8
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 1 964 087 raw tokens, 8 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/ftng-windows-build/spec.md: 23 строк, 2 требований, 2 сценариев

## Git

- Range: `f9c331a..d3f9b1d`
- 6 files changed, 26 insertions(+), 3 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

# Token cost: 2026-11-28-add-dist-automation

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-dist-automation`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T19:42:50+03:00 → 2026-11-28T19:49:51+03:00
- Source: `agent.log`
- Git at start: `1106430`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 227 241**  
uncached input: 208 943 · cache read: 10 239 104 · cache write: 0 · output: 18 298

- Raw processed tokens (включая cache read): 10 466 345
- Reasoning tokens (входит в output): 0
- API calls: 33
- Cache share of prompt: 98.0%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 10 466 345 raw tokens, 33 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/ftng-dist/spec.md: 33 строк, 3 требований, 3 сценариев

## Git

- Range: `1106430..e34ec6e`
- 19 files changed, 106 insertions(+), 13 deletions(-)
- Files: 19

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

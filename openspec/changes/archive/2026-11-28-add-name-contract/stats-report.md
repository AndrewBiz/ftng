# Token cost: 2026-11-28-add-name-contract

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-name-contract`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:59:08+03:00 → 2026-11-28T10:00:33+03:00
- Source: `agent.log`
- Git at start: `35b54a8`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 8 281**  
uncached input: 5 722 · cache read: 3 576 960 · cache write: 0 · output: 2 559

- Raw processed tokens (включая cache read): 3 585 241
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 585 241 raw tokens, 9 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-name-contract/spec.md: 46 строк, 4 требований, 5 сценариев

## Git

- Range: `35b54a8..d7401b8`
- 6 files changed, 48 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

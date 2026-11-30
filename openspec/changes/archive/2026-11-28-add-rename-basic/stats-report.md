# Token cost: 2026-11-28-add-rename-basic

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-rename-basic`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T10:54:01+03:00
- Source: `agent.log`
- Git at start: `da998bf`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 333 471**  
uncached input: 232 026 · cache read: 78 065 536 · cache write: 0 · output: 101 445

- Raw processed tokens (включая cache read): 78 399 007
- Reasoning tokens (входит в output): 0
- API calls: 187
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 78 399 007 raw tokens, 187 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/ftng-rename-basic/spec.md: 42 строк, 4 требований, 4 сценариев

## Git

- Range: `da998bf..fed6015`
- 6 files changed, 44 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

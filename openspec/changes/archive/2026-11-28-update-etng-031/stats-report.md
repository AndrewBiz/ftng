# Token cost: 2026-11-28-update-etng-031

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-update-etng-031`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T22:56:07+03:00 → 2026-11-28T22:58:30+03:00
- Source: `agent.log`
- Git at start: `d04f26e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 18 532**  
uncached input: 12 915 · cache read: 2 600 960 · cache write: 0 · output: 5 617

- Raw processed tokens (включая cache read): 2 619 492
- Reasoning tokens (входит в output): 0
- API calls: 13
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 619 492 raw tokens, 13 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 12 строк, 1 требований, 1 сценариев

## Git

- Range: `d04f26e..2b9a175`
- 8 files changed, 14 insertions(+), 5 deletions(-)
- Files: 8

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

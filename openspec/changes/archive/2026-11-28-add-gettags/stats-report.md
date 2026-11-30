# Token cost: 2026-11-28-add-gettags

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-gettags`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T17:08:38+03:00
- Source: `agent.log`
- Git at start: `1ea48f9`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 882 618**  
uncached input: 1 578 931 · cache read: 185 459 584 · cache write: 0 · output: 303 687

- Raw processed tokens (включая cache read): 187 342 202
- Reasoning tokens (входит в output): 0
- API calls: 529
- Cache share of prompt: 99.2%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 187 342 202 raw tokens, 529 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 41 строк, 4 требований, 4 сценариев

## Git

- Range: `1ea48f9..5b665f0`
- 6 files changed, 43 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

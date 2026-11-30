# Token cost: 2026-11-28-add-release-ci

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-release-ci`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T21:42:14+03:00 → 2026-11-28T21:44:10+03:00
- Source: `agent.log`
- Git at start: `cf600a7`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 9 306**  
uncached input: 5 697 · cache read: 2 239 488 · cache write: 0 · output: 3 609

- Raw processed tokens (включая cache read): 2 248 794
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 2 248 794 raw tokens, 7 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/ftng-release-ci/spec.md: 31 строк, 3 требований, 3 сценариев

## Git

- Range: `cf600a7..2f0cba4`
- 6 files changed, 33 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

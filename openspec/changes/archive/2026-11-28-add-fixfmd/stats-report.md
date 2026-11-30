# Token cost: 2026-11-28-add-fixfmd

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-fixfmd`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T16:28:09+03:00 → 2026-11-28T16:30:19+03:00
- Source: `agent.log`
- Git at start: `c377502`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 776**  
uncached input: 4 733 · cache read: 3 035 904 · cache write: 0 · output: 2 043

- Raw processed tokens (включая cache read): 3 042 680
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 042 680 raw tokens, 7 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-fixfmd/spec.md: 48 строк, 5 требований, 5 сценариев

## Git

- Range: `c377502..7672ee1`
- 6 files changed, 50 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

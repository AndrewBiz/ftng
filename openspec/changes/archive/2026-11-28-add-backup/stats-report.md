# Token cost: 2026-11-28-add-backup

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-backup`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T13:30:15+03:00 → 2026-11-28T16:07:47+03:00
- Source: `agent.log`
- Git at start: `dd28fc2`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 547 136**  
uncached input: 476 875 · cache read: 31 220 608 · cache write: 0 · output: 70 261

- Raw processed tokens (включая cache read): 31 767 744
- Reasoning tokens (входит в output): 0
- API calls: 95
- Cache share of prompt: 98.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 31 767 744 raw tokens, 95 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/ftng-backup/spec.md: 48 строк, 5 требований, 5 сценариев

## Git

- Range: `dd28fc2..dae9494`
- 6 files changed, 50 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

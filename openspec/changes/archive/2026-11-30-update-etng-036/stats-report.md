# Token cost: 2026-11-30-update-etng-036

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-30-update-etng-036`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T09:04:47+03:00 → 2026-11-30T09:06:51+03:00
- Source: `agent.log`
- Git at start: `f10c6b3`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 608**  
uncached input: 4 230 · cache read: 3 251 200 · cache write: 0 · output: 2 378

- Raw processed tokens (включая cache read): 3 257 808
- Reasoning tokens (входит в output): 0
- API calls: 7
- Cache share of prompt: 99.9%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 257 808 raw tokens, 7 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 11 строк, 1 требований, 1 сценариев

## Git

- Range: `f10c6b3..1446fdd`
- 6 files changed, 9 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

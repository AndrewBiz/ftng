# Token cost: 2026-11-28-update-etng-029

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-update-etng-029`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T21:58:42+03:00 → 2026-11-28T22:00:40+03:00
- Source: `agent.log`
- Git at start: `ef94176`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 8 422**  
uncached input: 5 389 · cache read: 3 392 128 · cache write: 0 · output: 3 033

- Raw processed tokens (включая cache read): 3 400 550
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 400 550 raw tokens, 9 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 12 строк, 1 требований, 1 сценариев

## Git

- Range: `ef94176..6581858`
- 6 files changed, 10 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

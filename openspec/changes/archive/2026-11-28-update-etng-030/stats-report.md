# Token cost: 2026-11-28-update-etng-030

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-update-etng-030`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T22:28:49+03:00 → 2026-11-28T22:30:48+03:00
- Source: `agent.log`
- Git at start: `e470aeb`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 8 630**  
uncached input: 5 648 · cache read: 4 167 808 · cache write: 0 · output: 2 982

- Raw processed tokens (включая cache read): 4 176 438
- Reasoning tokens (входит в output): 0
- API calls: 9
- Cache share of prompt: 99.9%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 4 176 438 raw tokens, 9 calls

## Artifacts

- Tasks: 5 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 11 строк, 1 требований, 1 сценариев

## Git

- Range: `e470aeb..a0b9caa`
- 6 files changed, 9 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

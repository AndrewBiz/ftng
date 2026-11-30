# Token cost: 2026-11-30-gettags-phtools-format

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-30-gettags-phtools-format`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-30T08:37:02+03:00 → 2026-11-30T08:38:45+03:00
- Source: `agent.log`
- Git at start: `668ff73`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 6 998**  
uncached input: 5 224 · cache read: 3 477 248 · cache write: 0 · output: 1 774

- Raw processed tokens (включая cache read): 3 484 246
- Reasoning tokens (входит в output): 0
- API calls: 8
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 484 246 raw tokens, 8 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 19 строк, 2 требований, 2 сценариев

## Git

- Range: `668ff73..6f8f309`
- 6 files changed, 17 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

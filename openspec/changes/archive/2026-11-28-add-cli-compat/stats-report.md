# Token cost: 2026-11-28-add-cli-compat

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-cli-compat`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T17:34:42+03:00
- Source: `agent.log`
- Git at start: `ccd533e`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 1 924 117**  
uncached input: 1 603 687 · cache read: 197 345 280 · cache write: 0 · output: 320 430

- Raw processed tokens (включая cache read): 199 269 397
- Reasoning tokens (входит в output): 0
- API calls: 555
- Cache share of prompt: 99.2%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 199 269 397 raw tokens, 555 calls

## Artifacts

- Tasks: 7 done / 0 open
- Specs: specs/ftng-cli-compat/spec.md: 36 строк, 3 требований, 4 сценариев

## Git

- Range: `ccd533e..a182bcb`
- 6 files changed, 38 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

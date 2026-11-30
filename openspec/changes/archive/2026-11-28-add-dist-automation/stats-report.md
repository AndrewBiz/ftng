# Token cost: 2026-11-28-add-dist-automation

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-dist-automation`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T19:46:29+03:00 → 2026-11-28T19:49:51+03:00
- Source: `agent.log`
- Git at start: `1106430`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 21 734**  
uncached input: 16 193 · cache read: 3 184 512 · cache write: 0 · output: 5 541

- Raw processed tokens (включая cache read): 3 206 246
- Reasoning tokens (входит в output): 0
- API calls: 17
- Cache share of prompt: 99.5%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 3 206 246 raw tokens, 17 calls

## Artifacts

- Tasks: 6 done / 0 open
- Specs: specs/ftng-dist/spec.md: 33 строк, 3 требований, 3 сценариев

## Git

- Range: `1106430..e34ec6e`
- 19 files changed, 106 insertions(+), 13 deletions(-)
- Files: 19

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

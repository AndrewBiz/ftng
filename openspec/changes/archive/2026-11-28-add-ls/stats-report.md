# Token cost: 2026-11-28-add-ls

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-add-ls`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T10:30:22+03:00
- Source: `agent.log`
- Git at start: `dd73877`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 228 536**  
uncached input: 158 344 · cache read: 51 220 736 · cache write: 0 · output: 70 192

- Raw processed tokens (включая cache read): 51 449 272
- Reasoning tokens (входит в output): 0
- API calls: 129
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 51 449 272 raw tokens, 129 calls

## Artifacts

- Tasks: 8 done / 0 open
- Specs: specs/ftng-ls/spec.md: 41 строк, 4 требований, 4 сценариев

## Git

- Range: `dd73877..541d8ba`
- 6 files changed, 43 insertions(+), 2 deletions(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

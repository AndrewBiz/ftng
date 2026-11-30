# Token cost: 2026-11-28-bootstrap-ftng

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-11-28-bootstrap-ftng`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-11-28T09:31:15+03:00 → 2026-11-28T09:44:40+03:00
- Source: `agent.log`
- Git at start: `d4f1561`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 55 733**  
uncached input: 40 321 · cache read: 13 134 336 · cache write: 0 · output: 15 412

- Raw processed tokens (включая cache read): 13 190 069
- Reasoning tokens (входит в output): 0
- API calls: 36
- Cache share of prompt: 99.7%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это сумма per-call `agent.log` за окно change, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `main (agent.log)`: 13 190 069 raw tokens, 36 calls

## Artifacts

- Tasks: 15 done / 0 open
- Specs: specs/ftng-bootstrap/spec.md: 48 строк, 4 требований, 5 сценариев

## Git

- Range: `d4f1561..172c86b`
- 6 files changed, 49 insertions(+), 1 deletion(-)
- Files: 6

## Warnings

- historical report from agent.log; no baseline was taken at change start
- agent.log covers main conversation calls; auxiliary calls are not included

## Method

Per-call `agent.log` usage inside the change window; `cost` excludes cache reads, `raw` includes them. Auxiliary calls are outside this source.

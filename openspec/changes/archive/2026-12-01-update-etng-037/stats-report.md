# Token cost: update-etng-037

- Repo: `/home/anb/work/ftng`
- Change: `openspec/changes/archive/2026-12-01-update-etng-037`
- Session: `20261125_105224_c23fff5d`
- Window: 2026-12-01T21:54:10+03:00 → 2026-12-01T21:56:11+03:00
- Source: `baseline`
- Git at start: `b13853a`
- Model: `deepseek-v4.1-flash` / `opencode-go`

## Tokens

**Cost tokens: 50 328**  
uncached input: 38 266 · cache read: 22 001 664 · cache write: 0 · output: 12 062

- Raw processed tokens (включая cache read): 22 051 992
- Reasoning tokens (входит в output): 3 669
- API calls: 55
- Cache share of prompt: 99.8%

`raw = input + cache_read + cache_write + output`; `cost = input + cache_write + output` (без cache read). Это дельта накопительных счётчиков Hermes за сессию baseline, не оценка по diff-у.

- Provider cost: не записан Hermes (0); токены — основной показатель

## By task

- `approval`: 902 raw tokens, 2 calls
- `background_review`: 0 raw tokens, 0 calls
- `compression`: 0 raw tokens, 0 calls
- `main`: 22 051 090 raw tokens, 53 calls
- `title_generation`: 0 raw tokens, 0 calls

## Artifacts

- Tasks: 4 done / 0 open
- Specs: specs/ftng-gettags/spec.md: 14 строк, 1 требований, 1 сценариев

## Git

- Range: `b13853a..b13853a`
- no changes
- Files: 0

## Warnings

- cost is a cumulative Hermes delta from baseline; includes auxiliary tasks
- agent.log is present as a cross-check; baseline is the reported total

## Method

Delta of cumulative `session_model_usage` counters between the baseline snapshot and finish; usage before the baseline is not included.

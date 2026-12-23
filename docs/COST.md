# Cost ledger

One row per work package, appended at its checkpoint (AGENTS.md, session protocol step 4). Read it as a trend: **cost per completed WP**. A WP at more than twice the median is a leak: a stale map, a grown entry file, rework, or a context left to grow past the ceiling (D-167).

| Date | WP | Model | Requests | Prompt tokens | Cached | Output | Cost | Decision |
|---|---|---|---|---|---|---|---|---|
| 2026-12-08 | M10.1 | opus-5.5 | 333 | 13.3M | 98% | 143k | $7.56 | /clear |
| 2026-12-08 | M10.2 (subagent fan-out) | opus-5.5 | 1542 | 6.1M | 97% | 52k | $3.55 | /clear |
| 2026-12-08 | M10.3b | opus-5.5 | 296 | 13.8M | 98% | 96k | $6.38 | /clear |
| 2026-12-08 | M10.3c1 | opus-5.5 | 356 | 17.4M | 98% | 89k | $7.39 | /clear |
| 2026-12-09 | BTM lab flake (one-off: 7 CI repro runs, local lab down) | opus-5.5 | 375 | 34.5M | 98% | 288.5k | $18.86 | /clear |
| 2026-12-09 | M10.3c2 | opus-5.5 | 507 | 41.8M | 98% | 260.8k | $19.82 | /clear |
| 2026-12-09 | M10.3c3 | opus-5.5 | 255 | 15.9M | 96% | 239.4k | $12.44 | /clear |
| 2026-12-09 | M10.3c4a | opus-5.5 | 390 | 24.1M | 97% | 197.4k | $13.46 | /clear |
| 2026-12-09 | M10.3c4b | opus-5.5 | 160 | 29.8M | 98% | 162.3k | $11.64 | /clear |
| 2026-12-09 | M10.3c4c | opus-5.5 | 217 | 11.8M | 96% | 212.3k | $10.33 | /clear |
| 2026-12-09 | Hygiene (D-168) | opus-5.5 | 202 | 6.2M | 96% | 56.1k | $4.21 | /clear |
| 2026-12-09 | M11 plan + M11.1a1 | opus-5.5 | 283 | 23.8M | 98% | 223.8k | $12.68 | /clear |
| 2026-12-09 | M11.1a2 | opus-5.5 | 209 | 9.2M | 96% | 101.7k | $6.73 | /clear |
| 2026-12-09 | M11.1b1 | opus-5.5 | 92 | 10.4M | 97% | 53.5k | $4.72 | /clear |
| 2026-12-22 | Review (D-170), not landed | opus-5.6 | 68 | 18.5M | 98% | 99.5k | $9.01 | new session |
| 2026-12-22 | Review (D-170), landed | opus-5.6 | 33 | 3.4M | 96% | 27.3k | $2.28 | /clear |

- Take the numbers from `just cost` at the checkpoint (the newest session transcript; it needs the token-optimization plugin, 0.4.1 or later). Prompt tokens are input + cache writes + cache reads; Cached is the reads' share.
- A session that spans several WPs gets one row per WP: subtract the previous row's session totals.
- Note a one-off in the WP column (`M10.2 (rework)`), so a bad week does not look like a bad rule. Keep about 20 rows.
- Baseline (2026-12-08): $6–8 per WP; cache reads are 40–47 % of it, cache writes 28–30 %, output 24–38 %.

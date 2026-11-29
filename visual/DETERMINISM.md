# Harness determinism check

Captured the frozen React baseline twice (`baseline-v1` vs a second run) and compared with the P0 gate.

Result: **80/80 states pass** — zero differing pixels (AA ignored), identical text hashes, geometry delta 0 px.

This proves the harness is stable enough to attribute future diffs to the Rust implementation rather than to rendering noise.

Reproduce:

```bash
cd visual
node capture.mjs --base http://localhost:4173 --out baseline --label baseline-v1 --repo ../../amithshettya.github.io
node capture.mjs --base http://localhost:4173 --out selftest --label selftest --repo ../../amithshettya.github.io
node compare.mjs --candidate selftest --report SELFTEST.md
```

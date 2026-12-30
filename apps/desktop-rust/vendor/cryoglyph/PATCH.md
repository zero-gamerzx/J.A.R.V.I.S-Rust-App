# Pilot viewport upload

Source [cryoglyph 0.1.0](https://github.com/iced-rs/cryoglyph) under MIT. Crates.io SHA-256 08bc795bdbccdbd461736fb163930a009da6597b226d6f6fce33e7a8eb6ec519.

Only src/viewport.rs differs from upstream library code. A per-viewport staging belt replaces the direct uniform upload on resolution changes. The manifest omits examples, benchmarks and development dependencies. See docs/phase-6a/perf/resize70.py and the pilot report for the resize control. Recheck the upstream path when updating Iced and remove the patch when direct writes no longer accumulate on this adapter.

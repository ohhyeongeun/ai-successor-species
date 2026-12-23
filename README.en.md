# Can AI Become a Successor Species to Humanity?

[한국어](README.md) | [English](README.en.md) | [简体中文](README.zh.md)

An academic working paper and verification code analyzing whether, if humanity went extinct or came near extinction through a neurological catastrophe or similar event, an AI/machine system could reproduce itself and persist as a successor lineage.

> This project does not claim AI will replace humanity. It is a conditional analysis, and scenario numbers are illustrative inputs, not measurements.

## Central claim

The conditions for a successor lineage form six gates — material closure, information fidelity, energy surplus, supply-chain reliability, autonomy, and population replacement — and they are **conjunctive**: failure of any one is failure of the whole. Present-day AI is a dependent artifact failing every gate except information fidelity, and in-principle possibility requires not software but an entire self-reproducing industrial ecology.

## Contents

- [paper.en.md](paper.en.md) — paper (English) · [paper.md](paper.md) (Korean) · [paper.zh.md](paper.zh.md) (Chinese)
- `lean/SuccessorModel.lean` — Lean 4 formalization (28 theorems, no sorry): error threshold, closure/stockpile bound, serial reliability, Allee threshold, conjunctive criteria, replicator selection
- `rust/` — scenario simulation CLI (9 tests): present-day AI, automated factory, von Neumann seed, synthetic cell, near-extinct remnant

## Run

```bash
cd rust && cargo test && cargo run -- --generations 50
cd lean && lake build   # requires Mathlib
```

## License

Apache-2.0

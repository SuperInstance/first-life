# PRE-REGISTRATION — first-life 0.1.2 multi-seed battery + persistence

Frozen before the first test run of this patch.
Worktree: `/home/proart/tmp/wt-grok7-firstlife`
Branch: `grok/grok7-firstlife-refine-20270101`
Source of truth: published crates.io tarball `first-life` 0.1.1, checksum `4f9ece5478621148f2801bcbfd34e4190fa730a9b4e56921dcf3732b19d41d4b`. Reserved files `Cargo.toml.orig` and `.cargo_vcs_info.json` were excluded from the worktree copy.
This file is not edited after the sha256 below is recorded. Kill text is never retuned.

Evidence labels: `[measured]` observed on this machine; `[design]` a choice, not an observation; `[inferred]` a reading of sources, not a run.

## Scope frozen here

Additive battery and persistence. The original bandit seed-1 life stays the baseline. Its goldens stay byte-identical.

(a) Multi-seed / multi-niche battery, pre-registered fixtures:

- niches: `bandit`, `grid`
- seeds: `1`, `2`, `3`
- sessions: `20`
- evals: `8`
- denominator: 6 lives = 3 seeds × 2 niches

`bandit` seed `1` is the original baseline. The other five lives are new. Each life is a full `run_life` replay. Digests for the five new lives are captured from the first real run after this freeze, then pinned. Those pins are goldens from a real run, not a retune of a kill.

(b) Persistence through `receipt-ledger` 0.2.0 `to_bytes` / `from_bytes` (strict decode, exact-index faults). `receipt-ledger` 0.2.0 tarball checksum `f25cc6a971ff1c4c620f8876531de62ddb882d1da616e8763c4882409bc24269`. The published 0.2.0 RESULTS say the 0.1.0 wire bytes are unchanged. This patch bumps the first-life dependency from `receipt-ledger` `0.1.0` to `0.2.0` so `Ledger::from_bytes_with_genesis` is available. Genesis for a first-life chain remains `first-life/v1`.

A persisted life image carries the `LifeConfig` (world, seed, sessions, evals) and the ledger image. Decode is strict. Replay re-runs the stored config and checks the chain.

(c) Byte-exact replay contract stays.

Out of scope:
- N6 cross-model recognition. Not in this patch.
- GPU rust-oracle re-run. Named in the blast-radius list. No published crate of that name was found at freeze time. Disclosed, not rebuilt.
- crates.io publish. Root publishes.

## Published baseline facts recorded before the first test

- first-life 0.1.1 depends on `dianoia` 0.2.0, `receipt-ledger` 0.1.0, `honest-core` 0.1.2. rust-version 1.77.
- Published lockfile version is 3.
- `data/life-chain.bin` is 2445 bytes, SHA-256 `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48`.
- Golden bandit seed 1: chain root `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e`; identity before `a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7`; identity after `41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431`; reward -142 → 230; 19 concepts; 1240/1280 concept-referential steps.
- Test inventory from reading published sources: `golden` 1, `milestone` 5, lib doctest 1, README doctest 1. VERIFY.md says 8 tests.
- Source hashes:
  - src/lib.rs `2fd9e124ae57a1994ce46b31677fed498f43d50003e3de8392037999d069093b`
  - src/bin/first-life.rs `37599470e7371f74397044f3f6b2678199aaf324354884f3b052a6b053583753`
  - tests/golden.rs `3fd0798749516073bf638ce4c389b0282a825235d810f56d751cec1f4be1f600`
  - tests/milestone.rs `5b580dca32db58c8aff129100ddb9f58132a9752e5f85bd974c7caee2c362d3b`
  - data/life-chain.bin `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48`

## Pre-registered kills

A miss is disclosed with both numbers. Thresholds, seeds, niches, and tamper index are not retuned after measurement.

### K1. Original 0.1.1 suite and goldens re-fire identically

- `cargo test --locked` on stable
- `cargo +1.77.0 test --locked`

Pass token: the original named tests pass, and `golden_bandit_life` still asserts the pins listed above. `data/life-chain.bin` SHA-256 stays `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48`. A moved golden is a finding.

Also required:

- `cargo +1.101.0 clippy --all-targets -- -D warnings`
- `cargo fmt --check`

If 0.1.1 has fmt or clippy drift, repair behavior-preservingly and disclose.

Lock procedure: published lock is v3. If a later cargo writes v4, and MSRV cargo cannot read it, move the lock aside, generate a lock the MSRV cargo can read, run `--locked`, restore the prior lock byte-identical. Committed lock stays v3 because MSRV 1.77 is below 1.78.

### K2. Each battery life replays byte-identical twice

For each of the 6 frozen fixtures, run `run_life` twice. Pass token: `to_bytes` equal and roots equal, printed as `n/6`. Also print the five new lives as `n/5`. A mismatch is a finding. The fixture list is not changed to drop a failing life.

### K3. Tampered persisted life refused at exact index

Persist the baseline bandit seed-1 life. Flip one bit of the stored head of record index 0 in the embedded ledger image. Strict decode / replay of that image must refuse and name exact index 0. Pass token: refused, index 0. A silent accept, or a refusal that does not name index 0, is a finding.

### K4. Seed / niche mismatch refused

Persist bandit seed 1. Then:

- replay with seed 2, same niche: refused
- replay with niche `grid`, same seed: refused

Pass token: 2/2 mismatches refused. The refused call must not return the other life's chain. A silent replay of a different life is a finding.

Matching replay of the persisted baseline must succeed and reproduce the golden chain bytes.

## Blast radius frozen here

Consumers named: `life-replay-cert`, `recognition-cert`, GPU rust-oracle.

Re-gate in scratch copies under `/home/proart/tmp/grok7-firstlife-blast/`:

- published `life-replay-cert` 0.1.1, tarball checksum `7c516165bcd669c7dac6c0296e64ffc2357d4a5637b67b142ff4fc26b9d5d36c`, pins `first-life` `0.1.1`
- published `recognition-cert` 0.1.1, tarball checksum `ffd5ff659b7f2daa6611f897fce58e9285bf7056f76828ece88c6ac3243bc5ae`, pins `first-life` `0.1.1`

Each scratch consumer keeps its published requirement and adds:

```toml
[patch.crates-io]
first-life = { path = ".../first-life candidate" }
```

Print each consumer `cargo test` count with its denominator. Resolved `first-life` in the consumer lock must be 0.1.2. Caret `^0.1.1` selects 0.1.2.

GPU rust-oracle is named and is not a crates.io sample in this freeze. That limit is disclosed.

## What this freeze does not authorize

- Changing the bandit seed-1 golden pins.
- Dropping a battery fixture after seeing its digest.
- N6 cross-model recognition.
- Publishing to crates.io.
- Pushing `main`, force-pushing, or deleting.

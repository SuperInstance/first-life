# Verify a life (a stranger's guide)

You do not need to trust the author. Everything below re-derives the result from the
recorded values on your own machine.

## 1. Build and test

```sh
cargo test            # 8 tests: development, replay, frozen control, recognition, tamper, golden, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

MSRV is 1.77 (inherited from `dianoia`). The lockfile is byte-identical across the
stable and 1.77 runs.

## 2. Run the life

```sh
cargo run --bin first-life
```

It prints the chain root, the identity before and after, the reward sums, the concept
count, the concept-referential step fraction, the recognition claim, and whether the
replay verifies. It writes the receipt chain to `data/life-chain.bin`.

The standard bandit life (seed 1, 20 sessions) must print:

```text
chain-root a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e
identity-before a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7
identity-after 41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431
baseline-reward -142
trained-reward 230
concepts 19
concept-referential-steps 1240/1280
claim VoiceRecognized
replay-verified true
```

## 3. Replay across two independent processes

```sh
cargo run --bin first-life
cp data/life-chain.bin /tmp/run1.bin
cargo run --bin first-life
cmp /tmp/run1.bin data/life-chain.bin && echo IDENTICAL
sha256sum data/life-chain.bin   # 6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48
```

The two chains must be byte-identical. This is the determinism claim, measured.

## 4. Re-fold the chain

`replay_verified` (in the library) extracts the recorded receipts, re-folds them from
the genesis `first-life/v1`, and checks the result against the original via
`receipt_ledger::replay_checked`. The golden test pins the root, the identity digests,
the reward sums, the concept and step counts, the chain length (20 receipts, 2445
bytes), and the chain SHA-256.

## 5. Tamper detection

Flip one bit of a recorded receipt payload and re-fold: `replay_checked` must fail.
The `tampered_chain_fails_replay` test does exactly this. A life whose chain can be
silently edited is not a receipt; this confirms it is.

## 6. What you have verified

- A mind developed (identity moved, reward rose, concepts grew from zero).
- The niche reproduces the understanding (two plantings, one chain root).
- The voice is concept-referential where a frozen control is empty (VoiceRecognized).
- The whole life replays byte-exactly and resists tampering.

You verified all of it from the rows, without trusting the author. That is the point.

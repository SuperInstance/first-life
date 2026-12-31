# first-life

One verifiable life of a developing integer mind. A blank mind is planted in a
niche (a world), develops over a number of sessions, and every session is recorded
as a receipt on a hash chain. The life is the chain. A second planting in the same
niche reproduces the same understanding byte-for-byte; a frozen control discovers
nothing. The whole life replays exactly, because the mind's integer arithmetic and
its per-step commitment salts are deterministic.

This is the smallest first milestone of a larger idea: one life a stranger can
replay and verify without trusting the author. It makes no consciousness claim. It
makes rows and receipts.

## What it measures

- **Development.** The mind's identity digest moves as it learns; its reward on
  held-out episodes rises; it admits concepts grown from zero.
- **Recognition.** Two independent plantings in the same niche produce the same
  chain root. The trained voice names discovered concepts in a closed reason
  grammar; a frozen blank control has no concepts. The recognition is classed
  `VoiceRecognized`, not a bare "recognized".
- **Replay.** Two independent processes produce a byte-identical receipt chain.
  Re-folding the chain from its genesis reproduces it; flipping one payload bit
  breaks the replay.

## Quickstart

```rust
use first_life::{run_life, recognize, replay_verified, LifeConfig, ClaimClass};

let cfg = LifeConfig::bandit();
let life = run_life(&cfg).unwrap();
assert!(life.identity_before != life.identity_after);
assert!(life.concepts > 0);
assert!(life.improved());
assert!(replay_verified(&life));

let rec = recognize(&cfg).unwrap();
assert!(rec.reconstituted);
assert_eq!(rec.claim, ClaimClass::VoiceRecognized);
```

Run the life and print the chain identity a stranger can check:

```text
cargo run --bin first-life
```

It writes the receipt chain to `data/life-chain.bin` and prints the chain root, the
identity before and after, the reward sums, the concept count, and the recognition
claim. The standard bandit life has chain root
`a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e`.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — the organs, the life lifecycle, the
  `LIFE1` receipt payload, why the replay is exact, and the recognition claim classes.
- [docs/VERIFY.md](docs/VERIFY.md) — a stranger's step-by-step guide to verifying a
  life without trusting the author.
- [docs/MILESTONE.md](docs/MILESTONE.md) — the pre-registered criteria, the measured
  run, the companion bridge, and the honest limits.

## The life lifecycle

Plant a blank mind, score it frozen (baseline), develop it session by session with a
receipt pushed per session, then score it frozen again (trained). The chain root is
the life's identity. Two plantings in the same niche reproduce it byte-for-byte; a
frozen control discovers nothing. See `docs/ARCHITECTURE.md` for the receipt payload
and the determinism argument, and `docs/VERIFY.md` to check it yourself.

## How it is built

Composes three published organs by version: `dianoia` (the developing integer
mind), `receipt-ledger` (the hash chain), and `honest-core` (the digest and verdict
vocabulary). Zero third-party dependencies beyond those. `#![forbid(unsafe_code)]`,
MSRV 1.77 (inherited from `dianoia`). The frozen kill criteria and the measured numbers are in `RESULTS.md`.

## Limits

The replay is measured across two processes on one machine; cross-hardware replay
rests on the integer determinism island (the mind is pure integer). One world, one
seed, twenty sessions: one life, not a society. "Life" and "voice" are operational
definitions, not claims about consciousness.

# Architecture

`first-life` composes three published organs into one verifiable life. It adds no
new mind and no new chain; it wires existing, gated parts together and records the
result so a stranger can check it.

## The organs

| Organ | Crate | What it contributes |
|---|---|---|
| The mind | `dianoia` 0.2.0 | A domain-blind integer mind that develops: earned log-odds bit weights, concepts discovered by an integer mutual-information threshold, a closed reason grammar, and an identity digest that *is* the current understanding. |
| The chain | `receipt-ledger` 0.2.0 | A hash chain of canonically encoded receipts (`RCPT1`), with `push`, `root`, `anchor`, `verify`, `replay_checked`, and strict `to_bytes` / `from_bytes` decode. |
| The vocabulary | `honest-core` 0.1.2 | The SHA-256 `Digest`, the closed `Verdict` vocabulary (Accept / Refuse / Inconclusive / CouldNotLook), and the canonical row conventions. |

## The life lifecycle

1. **Plant.** `Mind::blank(seed)` creates a mind with no understanding. Its identity
   digest is recorded as `identity_before`.
2. **Baseline.** The blank mind is frozen (`learn: false`) and scored on `evals`
   fresh episodes. The reward sum is `baseline_reward`.
3. **Develop.** For each of `sessions` episodes, a world is opened in the niche
   (`world_by_name(world, seed)`, `begin_episode(session)`), and
   `run_session(world, mind, learn: true)` advances the mind. After each session a
   receipt is pushed onto a fresh ledger (`Ledger::with_genesis(b"first-life/v1")`).
4. **Measure.** The trained mind is frozen and scored on the same eval episodes
   (`trained_reward`). Its identity digest is `identity_after`; its concept and step
   counts are read.

## The receipt payload (`LIFE1`)

Each session receipt carries the SHA-256 of a canonical payload:

```text
"LIFE1"            5 bytes
session            u32 LE
identity_after     32 bytes   (the mind's digest after this session)
transcript         32 bytes   (digest over the session's step transcript)
reward             i64 LE
concepts_after     u64 LE
steps              u32 LE
```

The receipt's `actor` is `mind`, `action_kind` is `train-session`, `verdict` is
`Accept`, and `timestamp_logical` is the session index. The ledger assigns `seq` on
push, so a caller cannot smuggle a position. The chain root is the life's identity.

## Why the replay is exact

Two facts make the life reproducible byte-for-byte:

- The mind is **pure integer** — no floats in the update loop, so there is no
  rounding drift. This is the integer determinism island (measured on RTX 4050:
  INT8 MMA == CPU oracle, 100 launches, zero divergence).
- The per-step commitment salt is a **pure function** of `(mind seed, world identity,
  step)` (`derive_salt`, SplitMix64). A replay reproduces every commitment, every
  reason, and the transcript digest.

So two independent plantings with the same config produce the same chain root and
the same `to_bytes`. `replay_checked` re-folds the chain from genesis and confirms it.

## Recognition claim classes

Recognition is never a bare "recognized". `recognize` plants twice and compares to a
frozen blank control, then derives a claim class (the `recognition-cert` vocabulary):

- **VoiceRecognized** — the two plantings reconstitute the same chain root and
  identity, the trained voice is concept-referential (its reasons name discovered
  concepts), and the frozen control has zero concepts.
- **GenericPreference** — the mind picked without a concept-referential voice.
- **InsufficientEvidence** — too few steps to classify.

The frozen control's identity moves by *facet creation* on first contact (the mind
registers that the world exists); it admits no concepts and earns no weights. The
distinction is concept discovery and concept-referential reasons, not a literally
unchanged identity.

## The persisted image (`FLP1`)

`persist_life` writes one life as a local byte string:

```text
"FLP1"             4 bytes
version            u8        1
world_len          u32 LE
world              UTF-8
seed               u64 LE
sessions           u32 LE
evals              u32 LE
ledger_len         u64 LE
ledger             receipt-ledger `to_bytes` image (`RLDG` v1)
```

`load_persisted` refuses a short header, bad magic, bad version, truncation,
trailing bytes, an empty or non-UTF-8 world, and a ledger that
`Ledger::from_bytes_with_genesis` refuses. Genesis stays out of band:
`first-life/v1`. A stored-head fault names the exact 0-based record index.
`replay_persisted` re-runs the stored config only when the requested world, seed,
sessions, and evals match. A mismatch is refused before the other life is run.

## The battery

0.1.2 pins six lives: niches `bandit` and `grid`, seeds 1, 2, and 3, twenty
sessions, eight evals. Bandit seed 1 is the original golden. The other five rows
are additive fixtures in `data/battery.tsv`. Each life still replays byte-exactly.

## What this is not

The baseline remains one world, one seed, twenty sessions. The battery is six
lives. A society, the cross-model voice frontier (N6), and the full niche
(room + shelf + codex + favorites) are later milestones.
"Life" and "voice" are operational definitions — a reproducible developmental
trajectory and a concept-referential reason grammar — not consciousness claims.

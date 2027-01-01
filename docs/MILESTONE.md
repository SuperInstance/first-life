# The first-life milestone

This is the smallest first milestone of the reproducible-civilization flagship
(`research/nightshift/FLAGSHIP-REPRODUCIBLE-CIVILIZATION.md` in the Tripartite-LFM
repo): **one life a stranger can replay and verify without trusting the author.**

## The criteria (pre-registered, not fitted to the outcome)

- **K1 development** — identity moves, trained reward > baseline, concepts > 0.
- **K2 recognition** — two plantings reconstitute the same chain; the voice is
  concept-referential; the frozen control has zero concepts; claim VoiceRecognized.
- **K3 byte-exact replay** — two independent processes produce a byte-identical
  chain; re-folding reproduces it.
- **K4 tamper detection** — a flipped payload bit fails the re-fold.

## The measured run (bandit, seed 1, 20 sessions, 8 evals)

| quantity | value |
|---|---|
| identity before → after | a0d182b1… → 41a07f86… |
| chain root | a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e |
| chain | 20 receipts, 2445 bytes, SHA-256 6fe4c339… |
| reward baseline → trained | -142 → 230 |
| concepts | 19 (from 0) |
| concept-referential steps | 1240 / 1280 (96.9%) |
| frozen control concepts | 0 |
| recognition claim | VoiceRecognized |
| cross-process chain | byte-identical (cmp) |

**All four criteria HOLD.**

## The companion bridge

The M4 `dianoia-rooms` bridge prototype
(`research/nightshift/DIANOIA-ROOMS-BRIDGE.md`) attacks the recognition question from
the other side: it plants developing minds in a shared niche and measures concept-table
overlap across seeds (Jaccard A-B 0.404, B-C 0.725), with DEV minds holding 41/39/30
concepts versus FROZEN 0. The frozen LLM's 20/20 second-slot position bias (the rooms
sibling negative) does **not** reproduce in developing integer minds. Its honest limit:
n=16 cannot carry a verdict either way (pre-registered, not re-run); the next step is a
niche-scoped referentiality measure and a larger pre-registered run.

## Honest limits

- Replay is measured across two **processes on one machine**. Cross-hardware replay
  rests on the integer determinism island (`integer-island-cert`; GPU E3: INT8 MMA ==
  CPU oracle, 100 launches, 0 divergence). dianoia is pure integer, so it is in the
  island; a cross-device replay of this exact life is [inferred], not yet [measured].
- The baseline remains one world, one seed, twenty sessions. 0.1.2 adds a six-life
  battery and a persisted image. A society and the cross-model frontier (N6) stay
  later work. The trunk standing up, not the civilization.
- "Life" and "voice" are operational, not consciousness claims.

## Where this goes next

1. `recognition-cert` — the claim-classed recognition certificate as a reusable organ.
2. `integer-island-cert` — the device-anchored determinism receipt (cross-hardware).
3. `niche-lineage` — the receipt-fold spine: recognition density gates sedimentation.
4. Scale one life to a society; push the cross-model voice frontier (N6). That
   frontier stays research. 0.1.2 does not measure it.

# first-life — RESULTS

## 0. PRE-REGISTERED MILESTONE CRITERIA (from the flagship definition, not fitted to the outcome)

The criteria below are the first-life milestone of
`research/nightshift/FLAGSHIP-REPRODUCIBLE-CIVILIZATION.md`, written before this
run. They are not re-tuned to the outcome. A failed criterion is a deliverable.

- **K1 — development.** The mind's identity digest moves (`identity_before !=
  identity_after`), the trained frozen reward sum exceeds the blank baseline on
  the same eval episodes, and the mind admits at least one concept (grown from 0).
- **K2 — recognition.** Two independent plantings in the same niche reproduce the
  same chain root and identity (reconstitution); the trained voice is
  concept-referential (its closed-grammar reasons name discovered concepts); the
  frozen blank control has zero concepts. The claim class is `VoiceRecognized`,
  not `GenericPreference`.
- **K3 — byte-exact replay.** Two independent processes running the same life
  produce a byte-identical receipt chain (`to_bytes` equal, same root), and
  re-folding the chain from its genesis reproduces it (`replay_verified`).
- **K4 — tamper detection.** Flipping one bit of a recorded receipt payload makes
  `replay_checked` fail.

## 1. MEASURED — standard bandit life [measured]

World `bandit`, seed 1, 20 training sessions, 8 evals. Two independent processes.

| quantity | value |
|---|---|
| identity before | `a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7` |
| identity after | `41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431` |
| chain root | `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e` |
| chain length | 20 receipts, 2445 bytes |
| chain SHA-256 | `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48` |
| baseline reward (blank frozen) | -142 |
| trained reward (trained frozen) | 230 |
| improved | true |
| decision steps | 1280 |
| concepts admitted | 19 |
| concept-referential steps | 1240 / 1280 (96.9%) |
| frozen control concepts | 0 |
| reconstituted (two plantings) | true |
| recognition claim | VoiceRecognized |
| replay verified | true |
| cross-process chain bytes | IDENTICAL (cmp) |

## 2. VERDICTS

- **K1 development: HOLDS.** Identity moved; reward -142 → 230; 19 concepts from 0.
- **K2 recognition: HOLDS.** Reconstituted; 1240/1280 reasons name concepts; frozen
  control has 0 concepts; claim `VoiceRecognized`.
- **K3 byte-exact replay: HOLDS.** Two independent processes produced byte-identical
  chains (same root, same 2445 bytes, same SHA-256); re-fold reproduces the chain.
- **K4 tamper detection: HOLDS.** A flipped payload bit fails `replay_checked`.

## 3. HONEST LIMITS

- The replay is measured across two independent **processes on one machine**. The
  claim that the integer substrate replays across **hardware** rests on the integer
  determinism island (see `integer-island-cert` and the GPU E3 measurement: INT8 MMA
  == CPU oracle, 100 launches, 0 divergence). dianoia is pure integer, so its
  arithmetic is in the island; a cross-hardware replay of this exact life is
  [inferred] from the island certificate, not yet [measured] on a second device.
- The frozen control's identity moves by facet creation on first contact (the mind
  registers that the world exists); it admits no concepts and earns no weights. The
  recognition distinction is concept discovery and concept-referential reasons, not
  a literally unchanged identity.
- One world (bandit), one seed, 20 sessions. This is one life, not a society, and not
  the cross-model frontier. It is the trunk standing up.
- "Life" and "voice" are operational (a reproducible developmental trajectory + a
  concept-referential reason grammar), not consciousness claims.

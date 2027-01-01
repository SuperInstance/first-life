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
- The baseline remains one world (bandit), one seed, 20 sessions. The 0.1.2 battery
  adds five further lives. This is still a small fixture set, and a society and the
  cross-model frontier stay later work. It is the trunk standing up.
- "Life" and "voice" are operational (a reproducible developmental trajectory + a
  concept-referential reason grammar), not consciousness claims.
- A persisted image is checked for envelope shape and ledger integrity. Without an
  out-of-band anchor, a consistent rewrite of a whole life is a different life, and
  the decode reports the chain it was given.

## 4. 0.1.2 BATTERY AND PERSISTENCE [measured]

PRE-REGISTRATION.md sha256
`ac953b2c84885c337552f4c1430c691f28727e96a7af7f34a9e903d34079731b`, frozen before
the first test of this patch. Kill thresholds were not re-tuned.

The battery is 3 seeds × 2 niches, 20 sessions, 8 evals. Digests for the five new
lives were captured from the first real run after the freeze, then pinned in
`data/battery.tsv` and `tests/battery.rs`. Bandit seed 1 is the original baseline.
Each life has 20 receipts and a 2445-byte chain.

| world | seed | root | identity after | reward | concepts | concept-referential | chain SHA-256 |
|---|---|---|---|---|---|---|---|
| bandit | 1 | `a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e` | `41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431` | -142 → 230 | 19 | 1240/1280 | `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48` |
| bandit | 2 | `7ee7c24a0725495154339d8a1c200cd9fb02aea00b2ae15368aa79a91641e515` | `43ca5b9de4055b14b8bc0c95530dd54a5891d219edc33a45d9ff36e7f500816d` | -68 → 230 | 19 | 1238/1280 | `6d4709c85bcd375b60e77fd300df5cde2c2f9974e78a28c708c2ed40038af5ca` |
| bandit | 3 | `7d4c792c226c88a7635c47d7b7269b3b3068ace5900c502806a8143a7c37bc05` | `6c91c13035c697c0a87e2f1e2fcf08b9df3a67b5be80162455f1e8bfb26fc8f2` | -126 → 228 | 19 | 1239/1280 | `4664ee8fa007e4a75404fed7efeda96ec20c06b1d832e9a8d18a69808707a389` |
| grid | 1 | `e6eb34103b89dc9f4fb7b5360f33462fcc8a4eb58a385c24a76d6bdbff321e9b` | `06ffcf754a6154fa28fb81ed3be0beedd260669bccf9e16ea8c02708cbb46c1e` | -55 → 254 | 21 | 74/153 | `7e02ddca366ad2e7ba01e4f891ed1d7bb75e991dd610ba34cf06d81b88bb15bb` |
| grid | 2 | `a80c7f57c2ad9c6a0b1b99913f9530ab5b61e1d31b978319a8f5ef838dafc6df` | `c088f5980fded3bb713d0c5929e8dcd1ef94c19bb3cb471d0859796992571e31` | -87 → 206 | 16 | 69/122 | `adcba3ca569c53f1c4b0760d15f007042ce069776073dc3aea45c99d79caf768` |
| grid | 3 | `3e9b8149c029c433ceb379c461dd1bcb0e88fa9832fd41994fb84ecf6e9060e2` | `55a2d8d1ee8e144eccd4c284a76b35a63dcbd3c13270d078391719a690689faf` | 26 → 150 | 18 | 75/121 | `68ae2cd2e3b138eaa1a96d2219df824f6d0c4d22f1596da2ea374832c04d3361` |

0.1.2 kills, measured on stable 1.99.1 and on MSRV 1.77.0:

- `cargo test --locked`: 13/13 on both toolchains (battery 1, golden 1,
  milestone 5, persistence 3, doctests 3).
- Original 0.1.1 suite re-fired: golden 1/1, milestone 5/5, and the original
  crate doctest. `data/life-chain.bin` SHA-256 stayed
  `6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48`.
- Two `cargo run --bin first-life` processes wrote byte-identical chains.
  The printed root, identities, rewards, and 1240/1280 matched the golden.
- Battery replay: `battery_replay 6/6`, `battery_new_replay 5/5`. Each life
  produced identical `to_bytes` on two plantings.
- Tampered persisted baseline: stored head of record 0 flipped; decode refused
  and named index 0. Printed `tamper_refused index=0/1`.
- Seed and niche mismatch: `mismatch_refused 2/2`. Seed 2 and niche `grid` were
  both refused against the persisted bandit seed-1 image.
- Matching replay of the persisted baseline reproduced the golden chain bytes
  and SHA-256.

`receipt-ledger` moved from 0.1.0 to 0.2.0 so the persisted image can be decoded
with `Ledger::from_bytes_with_genesis` over genesis `first-life/v1`. The bandit
seed-1 chain bytes stayed the 0.1.1 golden.

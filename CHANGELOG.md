# Changelog

## 0.1.2

- Additive multi-seed battery: seeds 1, 2, 3 in niches `bandit` and `grid`, each a full life with pinned digests in `data/battery.tsv`. The original bandit seed-1 goldens stay byte-identical.
- Persistence: `persist_life`, `load_persisted`, and `replay_persisted` export and replay a life through receipt-ledger 0.2.0 `to_bytes` / `from_bytes_with_genesis`. Decode is strict. A bad stored head is refused at the exact record index. A seed or niche mismatch is refused.
- Dependency bump: `receipt-ledger` 0.1.0 → 0.2.0. Genesis remains `first-life/v1`. The bandit seed-1 chain bytes stay the 0.1.1 golden.

## 0.1.1

- Expanded documentation: docs/ARCHITECTURE.md (organs, life lifecycle, LIFE1 receipt payload, determinism argument, claim classes), docs/VERIFY.md (a stranger's step-by-step verification guide), docs/MILESTONE.md (pre-registered criteria, measured run, companion bridge, limits). README links them. No code or golden changed.

## 0.1.0

- First life: a dianoia mind develops in a niche, every session a receipt on a hash chain; recognition vs a frozen control; byte-exact replay. Bandit golden: chain root a07e1d71, reward -142 to 230, 19 concepts, 1240/1280 concept-referential steps, VoiceRecognized.

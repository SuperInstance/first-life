//! Persistence kills: strict decode, exact-index tamper, seed/niche mismatch.

use first_life::{
    load_persisted, persist_life, replay_persisted, run_life, LifeConfig, PersistError,
};

fn hex(b: &[u8]) -> String {
    let mut s = String::new();
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

fn ledger_offset(image: &[u8]) -> usize {
    image
        .windows(4)
        .position(|w| w == b"RLDG")
        .expect("ledger magic in persisted image")
}

fn record0_head_offset(image: &[u8]) -> usize {
    let base = ledger_offset(image);
    // RLDG header is 45 bytes, then row_len u64, then the row, then the 32-byte head.
    let row_len_at = base + 45;
    let row_len =
        u64::from_le_bytes(image[row_len_at..row_len_at + 8].try_into().unwrap()) as usize;
    row_len_at + 8 + row_len
}

#[test]
fn persisted_baseline_replays_golden_chain() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).unwrap();
    let image = persist_life(&cfg, &life);
    let loaded = load_persisted(&image).unwrap();
    assert_eq!(loaded.cfg, cfg);
    assert_eq!(loaded.ledger.to_bytes(), life.ledger.to_bytes());
    let replayed = replay_persisted(&image, &cfg).unwrap();
    assert_eq!(replayed.ledger.to_bytes(), life.ledger.to_bytes());
    assert_eq!(
        hex(&replayed.ledger.root()),
        "a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e"
    );
    assert_eq!(
        hex(&receipt_ledger::payload_sha256(&replayed.ledger.to_bytes())),
        "6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48"
    );
}

#[test]
fn tampered_persisted_life_refused_at_index_0() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).unwrap();
    let mut image = persist_life(&cfg, &life);
    let head_at = record0_head_offset(&image);
    image[head_at] ^= 1;
    let err = load_persisted(&image).expect_err("tamper must refuse");
    assert_eq!(err.record_index(), Some(0), "exact index: {err}");
    let replay_err = replay_persisted(&image, &cfg).expect_err("tamper must refuse replay");
    assert_eq!(
        replay_err.record_index(),
        Some(0),
        "exact index: {replay_err}"
    );
    println!("tamper_refused index=0/1");
}

#[test]
fn seed_or_niche_mismatch_refused() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).unwrap();
    let image = persist_life(&cfg, &life);

    let mut seed_mismatch = cfg.clone();
    seed_mismatch.seed = 2;
    let seed_err = replay_persisted(&image, &seed_mismatch).expect_err("seed mismatch");
    match seed_err {
        PersistError::ConfigMismatch {
            stored_seed,
            requested_seed,
            ..
        } => {
            assert_eq!(stored_seed, 1);
            assert_eq!(requested_seed, 2);
        }
        other => panic!("expected ConfigMismatch, got {other}"),
    }

    let mut niche_mismatch = cfg.clone();
    niche_mismatch.world = "grid".into();
    let niche_err = replay_persisted(&image, &niche_mismatch).expect_err("niche mismatch");
    match niche_err {
        PersistError::ConfigMismatch {
            stored_world,
            requested_world,
            ..
        } => {
            assert_eq!(stored_world, "bandit");
            assert_eq!(requested_world, "grid");
        }
        other => panic!("expected ConfigMismatch, got {other}"),
    }
    println!("mismatch_refused 2/2");
}

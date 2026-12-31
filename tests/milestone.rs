//! The first-life milestone, measured. Pre-registered in RESULTS.md §0.

use first_life::{recognize, replay_verified, run_life, ClaimClass, LifeConfig};

#[test]
fn life_develops() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).unwrap();
    assert_ne!(life.identity_before, life.identity_after, "identity moved");
    assert!(life.concepts > 0, "concepts discovered");
    assert!(life.improved(), "trained reward > baseline");
    assert!(life.concept_referential_steps > 0, "voice names concepts");
    println!(
        "life: baseline={} trained={} concepts={} steps={} concept-referential={}/{}",
        life.baseline_reward,
        life.trained_reward,
        life.concepts,
        life.steps,
        life.concept_referential_steps,
        life.total_steps
    );
}

#[test]
fn replay_is_byte_exact_across_plantings() {
    let cfg = LifeConfig::bandit();
    let a = run_life(&cfg).unwrap();
    let b = run_life(&cfg).unwrap();
    assert_eq!(a.ledger.root(), b.ledger.root(), "same chain root");
    assert_eq!(a.identity_after, b.identity_after, "same understanding");
    assert_eq!(
        a.ledger.to_bytes(),
        b.ledger.to_bytes(),
        "byte-identical chain"
    );
    assert!(replay_verified(&a), "re-fold reproduces the chain");
}

#[test]
fn frozen_control_does_not_develop() {
    use dianoia::dianoia_core::session::run_session;
    use dianoia::dianoia_host::world_by_name;
    use dianoia::{Mind, SessionConfig};
    let mut mind = Mind::blank(1);
    let frozen = SessionConfig {
        learn: false,
        ..SessionConfig::default()
    };
    for s in 0..20u64 {
        let mut w = world_by_name("bandit", 1).unwrap();
        w.begin_episode(s);
        run_session(w.as_mut(), &mut mind, &frozen);
    }
    // A frozen session creates the world facet on first contact (the identity
    // moves by that alone) but admits no concepts and earns no weights.
    println!(
        "frozen concepts={} steps={}",
        mind.concept_count(),
        mind.step_count()
    );
    assert_eq!(mind.concept_count(), 0, "frozen mind discovers no concepts");
}

#[test]
fn recognition_is_voice_not_generic() {
    let cfg = LifeConfig::bandit();
    let rec = recognize(&cfg).unwrap();
    assert!(rec.reconstituted, "niche reproduces understanding");
    assert!(
        rec.voice_concept_referential,
        "trained voice names concepts"
    );
    assert_eq!(rec.frozen_concepts, 0, "frozen control has no concepts");
    assert!(rec.trained_concepts > 0);
    assert_eq!(rec.claim, ClaimClass::VoiceRecognized);
}

#[test]
fn tampered_chain_fails_replay() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).unwrap();
    let events: Vec<receipt_ledger::Receipt> = life.ledger.iter().map(|e| e.receipt).collect();
    let mut tampered = life.ledger.clone();
    tampered.get_mut(0).unwrap().receipt.payload_digest[0] ^= 1;
    assert!(
        receipt_ledger::replay_checked(&tampered, &events).is_err(),
        "tamper detected"
    );
}

//! The pinned output of the standard bandit life. Taken from a real run.

use first_life::{run_life, LifeConfig};

fn hex(b: &[u8]) -> String {
    let mut s = String::new();
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

#[test]
fn golden_bandit_life() {
    let life = run_life(&LifeConfig::bandit()).unwrap();
    assert_eq!(
        hex(&life.ledger.root()),
        "a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e"
    );
    assert_eq!(
        life.identity_before,
        "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7"
    );
    assert_eq!(
        life.identity_after,
        "41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431"
    );
    assert_eq!(life.baseline_reward, -142);
    assert_eq!(life.trained_reward, 230);
    assert_eq!(life.concepts, 19);
    assert_eq!(life.steps, 1280);
    assert_eq!(life.concept_referential_steps, 1240);
    assert_eq!(life.total_steps, 1280);
    assert_eq!(life.ledger.len(), 20);
    let chain = life.ledger.to_bytes();
    assert_eq!(chain.len(), 2445);
    assert_eq!(
        hex(&receipt_ledger::payload_sha256(&chain)),
        "6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48"
    );
}

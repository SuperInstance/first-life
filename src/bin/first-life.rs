//! Run one life and print the receipt-chain identity a stranger can verify.

use first_life::{recognize, replay_verified, run_life, LifeConfig};

fn hex(b: &[u8]) -> String {
    let mut s = String::new();
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

fn main() {
    let cfg = LifeConfig::bandit();
    let life = run_life(&cfg).expect("life runs");
    let rec = recognize(&cfg).expect("recognition runs");
    println!("world {}", cfg.world);
    println!("seed {}", cfg.seed);
    println!("sessions {}", cfg.sessions);
    println!("identity-before {}", life.identity_before);
    println!("identity-after {}", life.identity_after);
    println!("chain-root {}", hex(&life.ledger.root()));
    println!("chain-len {}", life.ledger.len());
    println!("baseline-reward {}", life.baseline_reward);
    println!("trained-reward {}", life.trained_reward);
    println!("improved {}", life.improved());
    println!("steps {}", life.steps);
    println!("concepts {}", life.concepts);
    println!(
        "concept-referential-steps {}/{}",
        life.concept_referential_steps, life.total_steps
    );
    println!("reconstituted {}", rec.reconstituted);
    println!("frozen-concepts {}", rec.frozen_concepts);
    println!("claim {:?}", rec.claim);
    println!("replay-verified {}", replay_verified(&life));
    std::fs::create_dir_all("data").ok();
    std::fs::write("data/life-chain.bin", life.ledger.to_bytes()).expect("write chain");
    println!("chain-bytes {}", life.ledger.to_bytes().len());
}

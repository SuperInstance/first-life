//! Pre-registered 3 seeds × 2 niches battery. Digests from a real run.

use first_life::{run_life, LifeConfig};

fn hex(b: &[u8]) -> String {
    let mut s = String::new();
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

struct Fixture {
    world: &'static str,
    seed: u64,
    root: &'static str,
    identity_before: &'static str,
    identity_after: &'static str,
    baseline_reward: i64,
    trained_reward: i64,
    concepts: usize,
    steps: u64,
    concept_referential_steps: usize,
    total_steps: usize,
    chain_sha256: &'static str,
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        world: "bandit",
        seed: 1,
        root: "a07e1d713b5222cc84b85d41efb6932de3ae84a18f8abe96debe446dce6d071e",
        identity_before: "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7",
        identity_after: "41a07f868a12a227b3fe406c14b794a51c6c0bebdf20e559593e1f097cc64431",
        baseline_reward: -142,
        trained_reward: 230,
        concepts: 19,
        steps: 1280,
        concept_referential_steps: 1240,
        total_steps: 1280,
        chain_sha256: "6fe4c339a01d6495c1845796acb85f8f2f607b7741c966b7791fafeaeb33ef48",
    },
    Fixture {
        world: "bandit",
        seed: 2,
        root: "7ee7c24a0725495154339d8a1c200cd9fb02aea00b2ae15368aa79a91641e515",
        identity_before: "060ea60e715b518a1c41650b6b0b3a0c0d780066a9761ad4bbaccdaac9da7c4b",
        identity_after: "43ca5b9de4055b14b8bc0c95530dd54a5891d219edc33a45d9ff36e7f500816d",
        baseline_reward: -68,
        trained_reward: 230,
        concepts: 19,
        steps: 1280,
        concept_referential_steps: 1238,
        total_steps: 1280,
        chain_sha256: "6d4709c85bcd375b60e77fd300df5cde2c2f9974e78a28c708c2ed40038af5ca",
    },
    Fixture {
        world: "bandit",
        seed: 3,
        root: "7d4c792c226c88a7635c47d7b7269b3b3068ace5900c502806a8143a7c37bc05",
        identity_before: "37f9f60e6d3a636fc6725b7f1f7fd212cdebbc3f72346fee326b28e53b61a7ed",
        identity_after: "6c91c13035c697c0a87e2f1e2fcf08b9df3a67b5be80162455f1e8bfb26fc8f2",
        baseline_reward: -126,
        trained_reward: 228,
        concepts: 19,
        steps: 1280,
        concept_referential_steps: 1239,
        total_steps: 1280,
        chain_sha256: "4664ee8fa007e4a75404fed7efeda96ec20c06b1d832e9a8d18a69808707a389",
    },
    Fixture {
        world: "grid",
        seed: 1,
        root: "e6eb34103b89dc9f4fb7b5360f33462fcc8a4eb58a385c24a76d6bdbff321e9b",
        identity_before: "a0d182b15229e52934631bf518c34d13fb8047340354008e42f6c9c8d505d7d7",
        identity_after: "06ffcf754a6154fa28fb81ed3be0beedd260669bccf9e16ea8c02708cbb46c1e",
        baseline_reward: -55,
        trained_reward: 254,
        concepts: 21,
        steps: 153,
        concept_referential_steps: 74,
        total_steps: 153,
        chain_sha256: "7e02ddca366ad2e7ba01e4f891ed1d7bb75e991dd610ba34cf06d81b88bb15bb",
    },
    Fixture {
        world: "grid",
        seed: 2,
        root: "a80c7f57c2ad9c6a0b1b99913f9530ab5b61e1d31b978319a8f5ef838dafc6df",
        identity_before: "060ea60e715b518a1c41650b6b0b3a0c0d780066a9761ad4bbaccdaac9da7c4b",
        identity_after: "c088f5980fded3bb713d0c5929e8dcd1ef94c19bb3cb471d0859796992571e31",
        baseline_reward: -87,
        trained_reward: 206,
        concepts: 16,
        steps: 122,
        concept_referential_steps: 69,
        total_steps: 122,
        chain_sha256: "adcba3ca569c53f1c4b0760d15f007042ce069776073dc3aea45c99d79caf768",
    },
    Fixture {
        world: "grid",
        seed: 3,
        root: "3e9b8149c029c433ceb379c461dd1bcb0e88fa9832fd41994fb84ecf6e9060e2",
        identity_before: "37f9f60e6d3a636fc6725b7f1f7fd212cdebbc3f72346fee326b28e53b61a7ed",
        identity_after: "55a2d8d1ee8e144eccd4c284a76b35a63dcbd3c13270d078391719a690689faf",
        baseline_reward: 26,
        trained_reward: 150,
        concepts: 18,
        steps: 121,
        concept_referential_steps: 75,
        total_steps: 121,
        chain_sha256: "68ae2cd2e3b138eaa1a96d2219df824f6d0c4d22f1596da2ea374832c04d3361",
    },
];

fn cfg_of(f: &Fixture) -> LifeConfig {
    LifeConfig {
        world: f.world.into(),
        seed: f.seed,
        sessions: 20,
        evals: 8,
    }
}

#[test]
fn battery_lives_replay_byte_identical_twice() {
    let mut matched = 0usize;
    let mut new_matched = 0usize;
    for fixture in FIXTURES {
        let cfg = cfg_of(fixture);
        let a = run_life(&cfg).unwrap();
        let b = run_life(&cfg).unwrap();
        let bytes_a = a.ledger.to_bytes();
        let bytes_b = b.ledger.to_bytes();
        assert_eq!(
            bytes_a, bytes_b,
            "{} seed {} chain bytes",
            fixture.world, fixture.seed
        );
        assert_eq!(
            a.ledger.root(),
            b.ledger.root(),
            "{} seed {} root",
            fixture.world,
            fixture.seed
        );
        assert_eq!(hex(&a.ledger.root()), fixture.root);
        assert_eq!(a.identity_before, fixture.identity_before);
        assert_eq!(a.identity_after, fixture.identity_after);
        assert_eq!(a.baseline_reward, fixture.baseline_reward);
        assert_eq!(a.trained_reward, fixture.trained_reward);
        assert_eq!(a.concepts, fixture.concepts);
        assert_eq!(a.steps, fixture.steps);
        assert_eq!(
            a.concept_referential_steps,
            fixture.concept_referential_steps
        );
        assert_eq!(a.total_steps, fixture.total_steps);
        assert_eq!(a.ledger.len(), 20);
        assert_eq!(bytes_a.len(), 2445);
        assert_eq!(
            hex(&receipt_ledger::payload_sha256(&bytes_a)),
            fixture.chain_sha256
        );
        matched += 1;
        if !(fixture.world == "bandit" && fixture.seed == 1) {
            new_matched += 1;
        }
        println!(
            "battery {} seed {} replay_twice=true root={}",
            fixture.world, fixture.seed, fixture.root
        );
    }
    println!("battery_replay {matched}/{}", FIXTURES.len());
    println!("battery_new_replay {new_matched}/5");
    assert_eq!(matched, 6);
    assert_eq!(FIXTURES.len(), 6);
    assert_eq!(new_matched, 5);
}

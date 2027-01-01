//! # first-life
//!
//! One verifiable life of a developing integer mind. A blank [`dianoia`] mind
//! is planted in a niche (a world), develops over a number of sessions, and
//! every session is recorded as a receipt on a hash chain. The life is the
//! chain. A second planting in the same niche reproduces the same understanding
//! byte-for-byte; a frozen control does not develop at all. The whole life
//! replays exactly, because the mind's integer arithmetic and its per-step
//! commitment salts are deterministic.
//!
//! This is the smallest first milestone of the reproducible-civilization
//! flagship: one life a stranger can replay and verify without trusting the
//! author. It makes no consciousness claim. It makes rows and receipts.
//!
//! ```
//! use first_life::{run_life, LifeConfig, replay_verified};
//! let cfg = LifeConfig::bandit();
//! let life = run_life(&cfg).expect("bandit life runs");
//! assert!(life.identity_before != life.identity_after, "the mind developed");
//! assert!(life.concepts > 0, "the mind discovered concepts");
//! assert!(replay_verified(&life), "the life replays byte-exactly");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// The README is a doctest, so the outsider-facing prose cannot rot.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

mod persist;

pub use persist::{
    load_persisted, persist_life, replay_persisted, PersistError, PersistedLife, LIFE_GENESIS,
    PERSIST_MAGIC, PERSIST_VERSION,
};

use dianoia::dianoia_core::session::run_session;
use dianoia::dianoia_host::world_by_name;
use dianoia::Digest;
use dianoia::{Mind, SessionConfig};
use honest_core::Verdict;
use receipt_ledger::{payload_sha256, Ledger, Receipt};

/// The configuration of one life: a niche (world), a seed, and a length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LifeConfig {
    /// The world name: `grid`, `bandit`, `sequence`, `ttt`, or `chess`.
    pub world: String,
    /// The mind seed and the training world seed.
    pub seed: u64,
    /// Training sessions (episodes) the mind lives through.
    pub sessions: u32,
    /// Frozen episodes scored before and after training.
    pub evals: u32,
}

impl LifeConfig {
    /// The short life: a bandit, twenty sessions, eight evals.
    pub fn bandit() -> Self {
        Self {
            world: "bandit".into(),
            seed: 1,
            sessions: 20,
            evals: 8,
        }
    }
}

/// One recorded life: the receipt chain plus the measured development.
#[derive(Clone, Debug)]
pub struct LifeRecord {
    /// The hash chain of session receipts. The life is this chain.
    pub ledger: Ledger,
    /// Identity digest of the blank mind, before any training.
    pub identity_before: String,
    /// Identity digest of the mind after training (it moved).
    pub identity_after: String,
    /// Reward sum of the blank frozen mind on the eval episodes.
    pub baseline_reward: i64,
    /// Reward sum of the trained frozen mind on the same episodes.
    pub trained_reward: i64,
    /// Decision steps the mind has lived.
    pub steps: u64,
    /// Concepts the mind admitted (grown from zero).
    pub concepts: usize,
    /// Steps whose closed-grammar reason names a discovered concept.
    pub concept_referential_steps: usize,
    /// Total decision steps observed across training sessions.
    pub total_steps: usize,
}

impl LifeRecord {
    /// True when the trained mind scored strictly more than its blank start.
    pub fn improved(&self) -> bool {
        self.trained_reward > self.baseline_reward
    }
}

/// Canonical payload bytes for one session receipt: the session index, the
/// identity after the session, the transcript digest, the reward, and the
/// concept and step counts. Little-endian, no floats.
fn session_payload(
    session: u32,
    identity_after: &Digest,
    transcript: &Digest,
    reward: i64,
    concepts: usize,
    steps: u32,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"LIFE1");
    out.extend_from_slice(&session.to_le_bytes());
    out.extend_from_slice(identity_after.as_bytes());
    out.extend_from_slice(transcript.as_bytes());
    out.extend_from_slice(&reward.to_le_bytes());
    out.extend_from_slice(&(concepts as u64).to_le_bytes());
    out.extend_from_slice(&steps.to_le_bytes());
    out
}

/// Score a frozen mind on `evals` fresh episodes (no learning).
fn evaluate(cfg: &LifeConfig, mind: &Mind) -> i64 {
    let frozen = SessionConfig {
        learn: false,
        ..SessionConfig::default()
    };
    let mut total = 0i64;
    for i in 0..u64::from(cfg.evals) {
        let mut probe = mind.clone();
        let wseed = if cfg.world == "grid" {
            cfg.seed + 1_000_000 + i * 13
        } else {
            cfg.seed
        };
        if let Some(mut world) = world_by_name(&cfg.world, wseed) {
            world.begin_episode(100_000 + i);
            let report = run_session(world.as_mut(), &mut probe, &frozen);
            total += report.total_reward;
        }
    }
    total
}

/// Run one life: plant a blank mind in the niche, develop it, and record every
/// session as a receipt on a fresh hash chain.
pub fn run_life(cfg: &LifeConfig) -> Result<LifeRecord, String> {
    if world_by_name(&cfg.world, cfg.seed).is_none() {
        return Err(format!("unknown world {:?}", cfg.world));
    }
    if cfg.evals == 0 || cfg.sessions == 0 {
        return Err("sessions and evals must be at least 1".into());
    }
    let blank = Mind::blank(cfg.seed);
    let identity_before = blank.identity_hex();
    let baseline_reward = evaluate(cfg, &blank);

    let mut mind = Mind::blank(cfg.seed);
    let mut ledger = Ledger::with_genesis(LIFE_GENESIS);
    let train = SessionConfig {
        learn: true,
        ..SessionConfig::default()
    };
    let mut concept_referential_steps = 0usize;
    let mut total_steps = 0usize;
    for session in 0..cfg.sessions {
        let mut world = world_by_name(&cfg.world, cfg.seed).expect("world checked");
        world.begin_episode(u64::from(session));
        let report = run_session(world.as_mut(), &mut mind, &train);
        for r in &report.records {
            total_steps += 1;
            if r.reason.contains("concept") {
                concept_referential_steps += 1;
            }
        }
        let payload = session_payload(
            session,
            &report.identity_after,
            &report.transcript,
            report.total_reward,
            report.concepts_after,
            report.steps,
        );
        let receipt = Receipt::new(
            "mind",
            "train-session",
            payload_sha256(&payload),
            Verdict::Accept,
            u64::from(session),
            None,
        );
        ledger.push(receipt).map_err(|e| format!("push: {e:?}"))?;
    }
    let trained_reward = evaluate(cfg, &mind);
    Ok(LifeRecord {
        ledger,
        identity_before,
        identity_after: mind.identity_hex(),
        baseline_reward,
        trained_reward,
        steps: mind.step_count(),
        concepts: mind.concept_count(),
        concept_referential_steps,
        total_steps,
    })
}

/// Re-fold the life from its genesis and recorded receipts and check that the
/// replay reproduces the original chain exactly. A stranger can run this.
pub fn replay_verified(record: &LifeRecord) -> bool {
    let events: Vec<Receipt> = record.ledger.iter().map(|e| e.receipt).collect();
    receipt_ledger::replay_checked(&record.ledger, &events).is_ok()
}

/// The claim class of a recognition event (the recognition-cert vocabulary).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimClass {
    /// The niche reproduces the understanding and the voice is concept-referential.
    VoiceRecognized,
    /// The mind picked without a concept-referential voice (generic preference).
    GenericPreference,
    /// Too little evidence to classify.
    InsufficientEvidence,
}

/// What recognition measured: reconstitution across plantings, and the voice.
#[derive(Clone, Debug)]
pub struct Recognition {
    /// Two independent plantings in the same niche produced the same chain root.
    pub reconstituted: bool,
    /// The trained voice names discovered concepts; the frozen control does not.
    pub voice_concept_referential: bool,
    /// Concepts in the trained mind.
    pub trained_concepts: usize,
    /// Concepts in the frozen blank control (zero).
    pub frozen_concepts: usize,
    /// The claim class derived from the evidence.
    pub claim: ClaimClass,
}

/// Recognize a voice: plant twice in the same niche, compare to a frozen control.
/// The niche is the unit; the voice is what grows in it.
pub fn recognize(cfg: &LifeConfig) -> Result<Recognition, String> {
    let a = run_life(cfg)?;
    let b = run_life(cfg)?;
    let reconstituted = a.ledger.root() == b.ledger.root() && a.identity_after == b.identity_after;
    let frozen = Mind::blank(cfg.seed);
    let frozen_concepts = frozen.concept_count();
    let voice_concept_referential = a.concepts > 0 && a.concept_referential_steps > 0;
    let claim = if a.total_steps == 0 {
        ClaimClass::InsufficientEvidence
    } else if reconstituted && voice_concept_referential && frozen_concepts == 0 {
        ClaimClass::VoiceRecognized
    } else {
        ClaimClass::GenericPreference
    };
    Ok(Recognition {
        reconstituted,
        voice_concept_referential,
        trained_concepts: a.concepts,
        frozen_concepts,
        claim,
    })
}

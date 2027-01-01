//! Persist and replay one life through a strict receipt-ledger image.
//!
//! The envelope carries the [`LifeConfig`] and the ledger bytes written by
//! [`receipt_ledger::Ledger::to_bytes`]. Decode uses
//! [`receipt_ledger::Ledger::from_bytes_with_genesis`] over genesis
//! `first-life/v1`. A seed or niche that does not match the stored config is
//! refused. A bad ledger record is refused at the exact index named by
//! receipt-ledger.

use receipt_ledger::{DecodeError, Ledger};

use crate::{run_life, LifeConfig, LifeRecord};

/// Genesis bytes of every first-life chain.
pub const LIFE_GENESIS: &[u8] = b"first-life/v1";

/// Magic at the start of a persisted life image.
pub const PERSIST_MAGIC: [u8; 4] = *b"FLP1";

/// Encoding version written by [`persist_life`].
pub const PERSIST_VERSION: u8 = 1;

/// Why a persisted life was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersistError {
    /// Input shorter than the fixed envelope header.
    ShortHeader,
    /// Magic is not [`PERSIST_MAGIC`].
    BadMagic,
    /// Version is not [`PERSIST_VERSION`].
    BadVersion,
    /// Input ended before a declared field.
    Truncated,
    /// Bytes remain after the declared ledger image.
    TrailingBytes,
    /// The stored world name is empty or not UTF-8.
    BadWorld,
    /// The requested config is not the stored config.
    ConfigMismatch {
        /// Config stored in the image.
        stored_world: String,
        /// Seed stored in the image.
        stored_seed: u64,
        /// World requested by the caller.
        requested_world: String,
        /// Seed requested by the caller.
        requested_seed: u64,
    },
    /// Strict ledger decode failed. `index` is the exact record index when
    /// receipt-ledger named one.
    Decode {
        /// Exact 0-based record index, when the fault is tied to a record.
        index: Option<usize>,
        /// Decode fault text.
        detail: String,
    },
    /// The stored chain did not match a fresh replay of the stored config.
    ReplayMismatch,
    /// Re-running the stored config failed.
    Run(String),
}

impl PersistError {
    /// Exact record index named by a decode fault, when there is one.
    pub fn record_index(&self) -> Option<usize> {
        match self {
            Self::Decode { index, .. } => *index,
            _ => None,
        }
    }
}

impl core::fmt::Display for PersistError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ShortHeader => f.write_str("persisted life is shorter than the header"),
            Self::BadMagic => f.write_str("persisted life magic is not FLP1"),
            Self::BadVersion => f.write_str("persisted life version is not 1"),
            Self::Truncated => f.write_str("persisted life is truncated"),
            Self::TrailingBytes => f.write_str("persisted life has trailing bytes"),
            Self::BadWorld => f.write_str("persisted life world name is empty or not UTF-8"),
            Self::ConfigMismatch {
                stored_world,
                stored_seed,
                requested_world,
                requested_seed,
            } => write!(
                f,
                "persisted life is {stored_world} seed {stored_seed}; requested {requested_world} seed {requested_seed}"
            ),
            Self::Decode {
                index: Some(i),
                detail,
            } => {
                write!(f, "persisted life record {i} refused: {detail}")
            }
            Self::Decode {
                index: None,
                detail,
            } => {
                write!(f, "persisted life decode refused: {detail}")
            }
            Self::ReplayMismatch => {
                f.write_str("persisted life chain does not match a fresh replay")
            }
            Self::Run(detail) => write!(f, "persisted life replay failed: {detail}"),
        }
    }
}

impl std::error::Error for PersistError {}

/// A decoded persisted life: the stored config and the strict ledger.
#[derive(Clone, Debug)]
pub struct PersistedLife {
    /// Config stored with the chain.
    pub cfg: LifeConfig,
    /// Strictly decoded receipt chain.
    pub ledger: Ledger,
}

fn decode_fault(err: DecodeError) -> PersistError {
    PersistError::Decode {
        index: err.record_index(),
        detail: err.to_string(),
    }
}

/// Export one life: config plus `Ledger::to_bytes`.
pub fn persist_life(cfg: &LifeConfig, life: &LifeRecord) -> Vec<u8> {
    let world = cfg.world.as_bytes();
    let ledger = life.ledger.to_bytes();
    let mut out = Vec::with_capacity(4 + 1 + 4 + world.len() + 8 + 4 + 4 + 8 + ledger.len());
    out.extend_from_slice(&PERSIST_MAGIC);
    out.push(PERSIST_VERSION);
    out.extend_from_slice(&(world.len() as u32).to_le_bytes());
    out.extend_from_slice(world);
    out.extend_from_slice(&cfg.seed.to_le_bytes());
    out.extend_from_slice(&cfg.sessions.to_le_bytes());
    out.extend_from_slice(&cfg.evals.to_le_bytes());
    out.extend_from_slice(&(ledger.len() as u64).to_le_bytes());
    out.extend_from_slice(&ledger);
    out
}

fn read_exact<'a>(bytes: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8], PersistError> {
    let end = pos.checked_add(len).ok_or(PersistError::Truncated)?;
    if end > bytes.len() {
        return Err(PersistError::Truncated);
    }
    let slice = &bytes[*pos..end];
    *pos = end;
    Ok(slice)
}

fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, PersistError> {
    let slice = read_exact(bytes, pos, 4)?;
    let mut arr = [0u8; 4];
    arr.copy_from_slice(slice);
    Ok(u32::from_le_bytes(arr))
}

fn read_u64(bytes: &[u8], pos: &mut usize) -> Result<u64, PersistError> {
    let slice = read_exact(bytes, pos, 8)?;
    let mut arr = [0u8; 8];
    arr.copy_from_slice(slice);
    Ok(u64::from_le_bytes(arr))
}

/// Strict decode of a [`persist_life`] image.
pub fn load_persisted(bytes: &[u8]) -> Result<PersistedLife, PersistError> {
    if bytes.len() < 5 {
        return Err(PersistError::ShortHeader);
    }
    if bytes[..4] != PERSIST_MAGIC {
        return Err(PersistError::BadMagic);
    }
    if bytes[4] != PERSIST_VERSION {
        return Err(PersistError::BadVersion);
    }
    let mut pos = 5;
    let world_len = read_u32(bytes, &mut pos)? as usize;
    let world_bytes = read_exact(bytes, &mut pos, world_len)?;
    let world = core::str::from_utf8(world_bytes).map_err(|_| PersistError::BadWorld)?;
    if world.is_empty() {
        return Err(PersistError::BadWorld);
    }
    let seed = read_u64(bytes, &mut pos)?;
    let sessions = read_u32(bytes, &mut pos)?;
    let evals = read_u32(bytes, &mut pos)?;
    let ledger_len_u64 = read_u64(bytes, &mut pos)?;
    let ledger_len = usize::try_from(ledger_len_u64).map_err(|_| PersistError::Truncated)?;
    let ledger_bytes = read_exact(bytes, &mut pos, ledger_len)?;
    if pos != bytes.len() {
        return Err(PersistError::TrailingBytes);
    }
    let ledger =
        Ledger::from_bytes_with_genesis(LIFE_GENESIS, ledger_bytes).map_err(decode_fault)?;
    Ok(PersistedLife {
        cfg: LifeConfig {
            world: world.to_string(),
            seed,
            sessions,
            evals,
        },
        ledger,
    })
}

/// Replay a persisted life only when `requested` matches the stored config.
///
/// A seed or niche mismatch is refused. The other life is not run.
pub fn replay_persisted(bytes: &[u8], requested: &LifeConfig) -> Result<LifeRecord, PersistError> {
    let stored = load_persisted(bytes)?;
    if stored.cfg != *requested {
        return Err(PersistError::ConfigMismatch {
            stored_world: stored.cfg.world,
            stored_seed: stored.cfg.seed,
            requested_world: requested.world.clone(),
            requested_seed: requested.seed,
        });
    }
    let replayed = run_life(&stored.cfg).map_err(PersistError::Run)?;
    if replayed.ledger.to_bytes() != stored.ledger.to_bytes() {
        return Err(PersistError::ReplayMismatch);
    }
    Ok(replayed)
}

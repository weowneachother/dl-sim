//! Consensus rules of Distribution Layer (DESIGN.md §3–§4, §3.3, §3.3c, §8b.2, §8c.5).
//!
//! Deterministic and float-free: what runs here is the same code the node will run.

mod cascade;
mod deleg;
mod identity;
mod reputation;
mod state;

pub use cascade::{cascade, cascade_embargo, CascadeResult, Debts, OwnersIndex};
pub use deleg::{kinds as deleg_kinds, Deleg, Grant, D_MAX, E_MAX, TO_MAX};
pub use reputation::{reputation, reputation_with, Rep, Teleport, REP_SCALE};
pub use identity::{effective_rep, Bind, BindKind, Deal, FineOutcome, Meta, EPOCH, EVASION_EPOCHS};
pub use state::{Account, AccountId, Bytes32, Dirty, Error, Holding, Params, Relation, State, Violation};

/// Units each account is divided into at birth (§3.2).
pub const U: i64 = 100_000_000;
/// Scale of the fractions `x` (1.0 = `X_SCALE`), equal to `U` so that `x · W ≤ 10¹⁶` fits in i64.
pub const X_SCALE: i64 = U;

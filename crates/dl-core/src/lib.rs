//! Reglas de consenso de Distribution Layer (DESIGN.md §3–§4, §3.3, §3.3c, §8b.2, §8c.5).
//!
//! Determinista y sin floats: lo que corre aquí es lo mismo que correrá el nodo.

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

/// Unidades en que nace dividida cada cuenta (§3.2).
pub const U: i64 = 100_000_000;
/// Escala de las fracciones `x` (1.0 = `X_SCALE`), igual a `U` para que `x · W ≤ 10¹⁶` quepa en i64.
pub const X_SCALE: i64 = U;

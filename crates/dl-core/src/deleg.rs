//! Delegated keys for agents (DESIGN.md §3.3c, Q31): the master key authorizes up to `D_MAX` keys with limits that
//! consensus validates. Here they are only stored and validated against the state; signatures, the type mask and the
//! computation of the cap per tx live in `dl-tx`.

use crate::{AccountId, Bytes32, Error, State, X_SCALE};

/// Slots per account (`slot ∈ [1, D_MAX]`; 0 is the master key in the `auth` vector).
pub const D_MAX: u8 = 8;
/// Maximum length of the counterparty list `to`.
pub const TO_MAX: usize = 16;
/// Maximum expiry, in epochs from the height of the `DELEGATE` (~1 year with epochs of 2016 blocks).
pub const E_MAX: u64 = 26;

/// Bits of `kinds`: what a delegated key may sign.
pub mod kinds {
    pub const EXCHANGE: u8 = 1;
    pub const DONATE: u8 = 2;
    /// Only as `payer` of a `CREATE_ACCOUNT`.
    pub const CREATE_ACCOUNT: u8 = 4;
    /// `EVASION_PROOF`, `SLASH_PROOF`, `CK_SLASH_PROOF` as `payer`.
    pub const PROOF: u8 = 8;
    pub const ALL: u8 = EXCHANGE | DONATE | CREATE_ACCOUNT | PROOF;
}

/// Current delegation of a slot, with its counters for the epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The agent's Schnorr BIP340 key (x-only).
    pub key: Bytes32,
    pub kinds: u8,
    /// Cap on what the account gives away per epoch through signatures of this delegated key, in `X_SCALE` scale.
    pub cap_x: i64,
    /// Allowed counterparties, in strictly increasing order; `None` = any.
    pub to: Option<Vec<Bytes32>>,
    /// Reserved: must be 0 in v1 (the delegated key does not sign `deal_ref`).
    pub max_deals: u16,
    pub deal_cap: u64,
    /// Expiry height: valid while `height ≤ expires`.
    pub expires: u64,
    /// Epoch of the counters; if the block's epoch is a different one, they are reset.
    pub epoch: u64,
    pub used_x: i64,
    pub used_deals: u16,
}

/// Delegation slot. The nonce survives revocation and re-delegation (anti-replay); `grant = None` is a revoked slot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deleg {
    pub nonce: u64,
    pub grant: Option<Grant>,
}

impl State {
    /// Slot `k` of `a`, if it was ever used.
    pub fn deleg(&self, a: AccountId, k: u8) -> Option<&Deleg> {
        self.accounts.get(a as usize)?.meta.delegs.get(&k)
    }

    /// Slot `k` of `a` for writing (creates it empty); marks its leaf.
    pub fn deleg_mut(&mut self, a: AccountId, k: u8) -> &mut Deleg {
        self.dirty.delegs.insert((a, k));
        self.accounts[a as usize].meta.delegs.entry(k).or_default()
    }

    /// Current delegation (not revoked; expiry is checked by whoever knows the height).
    pub fn grant(&self, a: AccountId, k: u8) -> Option<&Grant> {
        self.deleg(a, k)?.grant.as_ref()
    }

    /// `DELEGATE` (§3.3c): validates and writes the slot. Re-delegating an occupied slot replaces it, counters
    /// included; the slot's nonce is kept. `dl-tx` verifies that `key` is a valid key.
    pub fn delegate(&mut self, a: AccountId, slot: u8, g: Grant, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        if !(1..=D_MAX).contains(&slot) {
            return Err(Error::BadDelegate("slot outside [1, D_MAX]"));
        }
        if g.kinds == 0 || g.kinds & !kinds::ALL != 0 {
            return Err(Error::BadDelegate("kinds is empty or has unknown bits"));
        }
        if !(0..=X_SCALE).contains(&g.cap_x) {
            return Err(Error::BadDelegate("cap_x outside [0, 1]"));
        }
        if let Some(to) = &g.to {
            if to.len() > TO_MAX {
                return Err(Error::BadDelegate("to has more than TO_MAX accounts"));
            }
            if !to.windows(2).all(|w| w[0] < w[1]) {
                return Err(Error::BadDelegate("to is not in strictly increasing order"));
            }
        }
        if g.max_deals != 0 || g.deal_cap != 0 {
            return Err(Error::BadDelegate("max_deals and deal_cap must be 0 in v1"));
        }
        if g.expires < height || g.expires > height.saturating_add(E_MAX.saturating_mul(self.epoch_len)) {
            return Err(Error::BadDelegate("expires outside [height, height + E_MAX epochs]"));
        }
        let m = self.meta(a);
        if g.key == m.key {
            return Err(Error::BadDelegate("the delegated key is the master key"));
        }
        if m.delegs.iter().any(|(&k, d)| k != slot && d.grant.as_ref().is_some_and(|x| x.key == g.key)) {
            return Err(Error::BadDelegate("the key is already delegated in another slot"));
        }
        if g.used_x != 0 || g.used_deals != 0 {
            return Err(Error::BadDelegate("counters are not zero"));
        }
        self.deleg_mut(a, slot).grant = Some(g);
        Ok(())
    }

    /// `REVOKE_DELEGATE`: effective immediately; the slot keeps only its nonce.
    pub fn revoke_delegate(&mut self, a: AccountId, slot: u8) -> Result<(), Error> {
        self.check_id(a)?;
        if self.grant(a, slot).is_none() {
            return Err(Error::BadDelegate("slot without delegation"));
        }
        self.deleg_mut(a, slot).grant = None;
        Ok(())
    }

    /// Revokes all delegations of `a` (`ROTATE_KEY`, §3.3c). Returns how many there were.
    pub fn revoke_all_delegates(&mut self, a: AccountId) -> usize {
        let live: Vec<u8> =
            self.meta(a).delegs.iter().filter(|(_, d)| d.grant.is_some()).map(|(&k, _)| k).collect();
        for &k in &live {
            self.deleg_mut(a, k).grant = None;
        }
        live.len()
    }

    /// `x_min` that an `EXCHANGE` between `a` and `b` would require today (§4.2): that of a new relationship, or 0.
    pub fn exchange_x_min(&self, a: AccountId, b: AccountId) -> i64 {
        let new_relation = !self.relations.contains_key(&(a.min(b), a.max(b)));
        if new_relation || !self.params.min_per_relation { self.params.x_min } else { 0 }
    }
}

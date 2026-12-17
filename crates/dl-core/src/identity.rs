//! Identity, keys, declared addresses, evasions and fines (DESIGN.md §3.3b, §8b.1, §8c.2–§8c.5).
//!
//! No cryptography: here things are only stored and validated against the state. Signatures and hashes live in
//! `dl-tx`.

use std::collections::BTreeMap;

use crate::{AccountId, Bytes32, Error, Holding, State};

/// Blocks per epoch on mainnet (§3.3). The chain uses `State::epoch_len`.
pub const EPOCH: u64 = 2016;
/// Epochs a proven evasion stays active for reputation (§8c.5).
pub const EVASION_EPOCHS: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindKind {
    /// Sale address: a valid `pay_to` for the DL invoice.
    Sale,
    /// Distribution address: what enters it is distributed according to `W[·][A]`.
    Dist,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    pub kind: BindKind,
    pub added: u64,
    /// Height of the `UNBIND`. It still counts as declared for one more epoch (§8c.2).
    pub removed: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meta {
    /// Public `id` = hash of the creation key; fixed forever.
    pub id: Bytes32,
    /// Current Schnorr key (x-only, BIP340).
    pub key: Bytes32,
    /// Next expected nonce of the txs this account pays for.
    pub nonce: u64,
    /// Heights of each `ROTATE_KEY`, public (§3.3b).
    pub rotations: Vec<u64>,
    /// Previous keys, in order: a double signature with an already rotated key is still proof (§6).
    pub old_keys: Vec<Bytes32>,
    /// Heights of each proven evasion; the record is permanent (§8c.5).
    pub evasions: Vec<u64>,
    /// Unpaid fine, in units of value (§8c.5 point 4).
    pub debt: u128,
    /// `(rail, address) → declaration`.
    pub binds: BTreeMap<(u32, Vec<u8>), Bind>,
    /// BLS checkpoint key registered with `STAKE` (§8b.6).
    pub bls: Option<[u8; 48]>,
    /// Delegated key slots (§3.3c), each with its own leaf `deleg/{id}/{slot}`.
    pub delegs: BTreeMap<u8, crate::Deleg>,
}

/// A deal with `deal_ref`: who signed it and at what height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deal {
    pub a: AccountId,
    pub b: AccountId,
    pub height: u64,
    /// One report per `deal_ref` (§8c.3).
    pub reported: bool,
}

/// Result of collecting a fine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FineOutcome {
    /// Value collected in this call.
    pub collected: u128,
    /// Debt that remains.
    pub debt: u128,
    /// Units handed over: `(recipient, account j, n)`.
    pub transfers: Vec<(AccountId, AccountId, i64)>,
}

impl State {
    /// Account with identity. `dl-tx` verifies that `id = H(key)`.
    pub fn create_keyed(&mut self, id: Bytes32, key: Bytes32, reserve: i64) -> Result<AccountId, Error> {
        if self.by_id.contains_key(&id) {
            return Err(Error::DuplicateId(id));
        }
        let a = self.create_account_with_reserve(reserve)?;
        self.accounts[a as usize].meta = Meta { id, key, ..Default::default() };
        self.by_id.insert(id, a);
        self.dirty.accounts.insert(a);
        Ok(a)
    }

    pub fn lookup(&self, id: &Bytes32) -> Result<AccountId, Error> {
        self.by_id.get(id).copied().ok_or(Error::UnknownId(*id))
    }

    pub fn meta(&self, a: AccountId) -> &Meta {
        &self.accounts[a as usize].meta
    }

    pub fn meta_mut(&mut self, a: AccountId) -> &mut Meta {
        self.dirty.accounts.insert(a);
        &mut self.accounts[a as usize].meta
    }

    /// `ROTATE_KEY` (§3.3b): effective immediately; the height stays in the public history. Revokes all delegations
    /// (§3.3c): whoever buys the account does not inherit the seller's agents.
    pub fn rotate_key(&mut self, a: AccountId, new_key: Bytes32, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        self.revoke_all_delegates(a);
        let m = self.meta_mut(a);
        let old = std::mem::replace(&mut m.key, new_key);
        m.old_keys.push(old);
        m.rotations.push(height);
        Ok(())
    }

    /// `BIND` (§8b.1): declare or re-declare an address. In force from this block.
    pub fn bind(&mut self, a: AccountId, rail: u32, addr: Vec<u8>, kind: BindKind, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        self.dirty.binds.insert((a, rail, addr.clone()));
        self.meta_mut(a).binds.insert((rail, addr), Bind { kind, added: height, removed: None });
        Ok(())
    }

    /// `UNBIND`: the address stays valid for one epoch (§8c.2), so that nobody removes it just before a payment.
    pub fn unbind(&mut self, a: AccountId, rail: u32, addr: &[u8], height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        match self.accounts[a as usize].meta.binds.get_mut(&(rail, addr.to_vec())) {
            Some(b) if b.removed.is_none() => {
                b.removed = Some(height);
                self.dirty.binds.insert((a, rail, addr.to_vec()));
                Ok(())
            }
            _ => Err(Error::BadInvoice("address not declared")),
        }
    }

    /// Was `addr` a declared sale address of `a` at that height?
    pub fn is_declared_sale(&self, a: AccountId, rail: u32, addr: &[u8], height: u64) -> bool {
        self.meta(a).binds.get(&(rail, addr.to_vec())).is_some_and(|b| {
            b.kind == BindKind::Sale && b.added <= height && b.removed.is_none_or(|r| height < r + self.epoch_len)
        })
    }

    /// Did `a` have any declared distribution address on that rail at that height? (§8b.1). Same window as for sale
    /// addresses: an `UNBIND` stays valid for one epoch.
    pub fn has_dist_bind(&self, a: AccountId, rail: u32, height: u64) -> bool {
        self.meta(a).binds.iter().any(|((r, _), b)| {
            *r == rail
                && b.kind == BindKind::Dist
                && b.added <= height
                && b.removed.is_none_or(|x| height < x + self.epoch_len)
        })
    }

    /// Records the `deal_ref` of an `EXCHANGE`. Several exchanges of the same deal share a `deal_ref`: the first one
    /// counts.
    pub fn record_deal(&mut self, deal_ref: Bytes32, a: AccountId, b: AccountId, height: u64) {
        if !self.deals.contains_key(&deal_ref) {
            self.deals.insert(deal_ref, Deal { a, b, height, reported: false });
            self.dirty.deals.insert(deal_ref);
        }
    }

    /// `EVASION_PROOF` (§8c.3) on the already decoded fields of the invoice. Returns the seller account. The hash
    /// `deal_ref = H(invoice)` is computed by `dl-tx`.
    pub fn prove_evasion(
        &mut self,
        deal_ref: Bytes32,
        seller: AccountId,
        buyer: AccountId,
        rail: u32,
        pay_to: &[u8],
        height: u64,
    ) -> Result<AccountId, Error> {
        let deal = *self.deals.get(&deal_ref).ok_or(Error::BadInvoice("deal_ref without EXCHANGE"))?;
        if deal.reported {
            return Err(Error::BadInvoice("already reported"));
        }
        if (seller, buyer) != (deal.a, deal.b) && (seller, buyer) != (deal.b, deal.a) {
            return Err(Error::BadInvoice("the invoice does not name those who signed"));
        }
        if self.is_declared_sale(seller, rail, pay_to, deal.height) {
            return Err(Error::BadInvoice("pay_to is declared"));
        }
        self.deals.get_mut(&deal_ref).expect("exists").reported = true;
        self.dirty.deals.insert(deal_ref);
        self.meta_mut(seller).evasions.push(height);
        Ok(seller)
    }

    /// Evasions active at that height (§8c.5 point 5). With unpaid debt, at least one.
    pub fn active_evasions(&self, a: AccountId, height: u64) -> u32 {
        let m = self.meta(a);
        let n = m.evasions.iter().filter(|&&h| h <= height && height < h + EVASION_EPOCHS * self.epoch_len).count() as u32;
        if m.debt > 0 { n.max(1) } else { n }
    }

    /// Current debts for garnishment of the flow (§8c.5 point 4b): a single debt per account, in the units of value
    /// of `Meta::debt` (Q28). Only accounts with debt.
    pub fn debts(&self) -> crate::Debts {
        self.accounts
            .iter()
            .enumerate()
            .filter(|(_, acc)| acc.meta.debt > 0)
            .map(|(i, acc)| (i as AccountId, acc.meta.debt))
            .collect()
    }

    /// Deducts from `Meta::debt` what was paid by garnishment in a cascade (`CascadeResult::embargoed`).
    pub fn settle_embargo(&mut self, embargoed: &BTreeMap<AccountId, u128>) {
        for (&a, &paid) in embargoed {
            let m = self.meta_mut(a);
            m.debt = m.debt.saturating_sub(paid);
        }
    }

    /// Garnishment of the flow applied to the state (§8c.5 point 4b, Q28): cascade of an income `amount` entering the
    /// distribution address of `a`, with the current debts (`debts`), and deduction of what was garnished from
    /// `Meta::debt` (`settle_embargo`). Returns the amount garnished per debtor. Without debts it traverses nothing
    /// and returns empty: the result does not depend on the ownership graph (deterministic and cheap in the normal
    /// case).
    ///
    /// A single debt per account, compared 1:1 with `amount` (Q28, no conversion per rail).
    pub fn apply_embargo(&mut self, a: AccountId, amount: u64, dust: u64, max_hops: usize) -> BTreeMap<AccountId, u128> {
        let mut debts = self.debts();
        if debts.is_empty() || amount == 0 {
            return BTreeMap::new();
        }
        let idx = crate::OwnersIndex::build(self);
        let res = crate::cascade_embargo(&idx, &mut debts, a, amount, dust, max_hops);
        self.settle_embargo(&res.embargoed);
        res.embargoed
    }

    /// Collects `value` (plus the previous debt) from the portfolio of `a` (§8c.5): first holdings in other accounts,
    /// then self-ownership, at `price(j)` of value per unit. Of each entry, 10% goes to the reporter and 90% to the
    /// owners of `a` in proportion to `W[·][a]` (the floor remainders, to the reporter). Everything arrives as an
    /// unendorsed donation (§4.4). What cannot be covered remains as debt.
    pub fn collect_fine(
        &mut self,
        a: AccountId,
        reporter: AccountId,
        value: u128,
        price: impl Fn(AccountId) -> u128,
    ) -> Result<FineOutcome, Error> {
        self.check_id(a)?;
        self.check_id(reporter)?;
        if a == reporter {
            return Err(Error::SameAccount);
        }
        let mut debt = self.meta(a).debt + value;
        // Owners of `a` before the collection: restitution goes to those who did not receive their part.
        let owners: Vec<(AccountId, i64)> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|&(i, _)| i as AccountId != a)
            .filter_map(|(i, acc)| acc.holdings.get(&a).map(|h| (i as AccountId, h.w)))
            .collect();
        let owned: i64 = owners.iter().map(|o| o.1).sum();
        let order: Vec<AccountId> = {
            let h = &self.accounts[a as usize].holdings;
            h.keys().copied().filter(|&j| j != a).chain(h.contains_key(&a).then_some(a)).collect()
        };
        let mut out = FineOutcome::default();
        let mut collected = 0u128;
        for j in order {
            if debt == 0 {
                break;
            }
            let p = price(j);
            let h = self.holding(a, j);
            let free = h.w - h.s - h.r;
            if p == 0 || free <= 0 {
                continue;
            }
            let units = (debt.div_ceil(p)).min(free as u128) as i64;
            let paid = (units as u128 * p).min(debt);
            debt -= paid;
            collected += paid;
            let d_we = (units as i128 * (h.we - h.s - h.r) as i128 / free as i128) as i64;
            self.apply_out(a, &[(j, Holding { w: units, we: d_we, s: 0, r: 0 })]);
            let to_owners = if owned > 0 { units - units / 10 } else { 0 };
            let mut given = 0i64;
            for &(i, w) in &owners {
                let n = (to_owners as i128 * w as i128 / owned as i128) as i64;
                if n > 0 {
                    self.accounts[i as usize].holdings.entry(j).or_default().w += n;
                    self.dirty.holdings.insert((i, j));
                    out.transfers.push((i, j, n));
                    given += n;
                }
            }
            let rest = units - given;
            if rest > 0 {
                self.accounts[reporter as usize].holdings.entry(j).or_default().w += rest;
                self.dirty.holdings.insert((reporter, j));
                out.transfers.push((reporter, j, rest));
            }
        }
        self.meta_mut(a).debt = debt;
        out.collected = collected;
        out.debt = debt;
        Ok(out)
    }
}

/// Effective reputation `r · γ^active` with `γ = 1/2` (§8c.5).
pub fn effective_rep(r: crate::Rep, active: u32) -> crate::Rep {
    if active >= 64 { 0 } else { r >> active }
}

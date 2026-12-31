use std::collections::{BTreeMap, BTreeSet};

use crate::{U, X_SCALE};

/// Internal index of an account: its creation order. Deterministic, so it is the same on all nodes.
pub type AccountId = u32;
/// 32-byte hash or key.
pub type Bytes32 = [u8; 32];

/// Holding of `i` in account `j`: economic total `w`, endorsed part `we` (§4.4), staked part `s` (§6) and reserve `r`
/// (§3.4, only in self-ownership), with `0 ≤ s + r ≤ we ≤ w`. What is staked or reserved is frozen: it does not enter
/// exchanges or donations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    pub w: i64,
    pub we: i64,
    pub s: i64,
    pub r: i64,
}

impl Holding {
    fn free_w(&self) -> i64 {
        self.w - self.s - self.r
    }
    fn free_we(&self) -> i64 {
        self.we - self.s - self.r
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    /// Sparse portfolio `j → (W, W_e)`. Never stores entries with `w == 0`.
    pub holdings: BTreeMap<AccountId, Holding>,
    pub activated: bool,
    /// Identity and keys, evasions and addresses (§3.3b, §8b.1, §8c.5). Empty in the simulator's accounts.
    pub meta: crate::identity::Meta,
}

/// Consensus constants that the simulator sweeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Forced minimum of §4.2, in `X_SCALE` scale.
    pub x_min: i64,
    /// Experimental (not decided): dust threshold θ. An exchange does not move portions < θ and, if it would leave a
    /// free remainder < θ, it moves the whole free entry. 0 = no threshold.
    pub dust_min: i64,
    /// Q20: `x_min` only in the first exchange of each pair. `false` = minimum per transaction (for comparison).
    pub min_per_relation: bool,
    /// Cap on the self-ownership reserve an account can set at creation (§3.4), in units.
    pub reserve_max: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnknownAccount(AccountId),
    UnknownId(Bytes32),
    DuplicateId(Bytes32),
    BadInvoice(&'static str),
    SameAccount,
    FractionOutOfRange(i64),
    NonPositiveAmount(i64),
    InsufficientHolding { have: i64, want: i64 },
    ReserveOutOfRange(i64),
    AlreadySlashed,
    /// Invalid `DELEGATE` / `REVOKE_DELEGATE` (§3.3c).
    BadDelegate(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    Conservation { account: AccountId, sum: i64 },
    EndorsedExceedsTotal { holder: AccountId, of: AccountId },
    StakeExceedsEndorsed { holder: AccountId, of: AccountId },
    NonPositive { holder: AccountId, of: AccountId },
    DanglingReference { holder: AccountId, of: AccountId },
    BadRelation { lo: AccountId, hi: AccountId },
    ReserveOutsideSelf { holder: AccountId, of: AccountId },
}

/// Piggy bank of a relationship (Q21): `x` owed and not yet transferred, in `X_SCALE` scale. `owed[0]` is owed by the
/// lower account to the higher one; `owed[1]`, the other way round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relation {
    pub owed: [i64; 2],
}

/// What changed since the last `take_dirty` (to write only those leaves of the SMT, NODE_PLAN §4). It is a superset:
/// marking something that did not change only rewrites the same leaf. It takes no part in state equality.
#[derive(Clone, Debug, Default)]
pub struct Dirty {
    pub accounts: BTreeSet<AccountId>,
    pub holdings: BTreeSet<(AccountId, AccountId)>,
    pub relations: BTreeSet<(AccountId, AccountId)>,
    pub deals: BTreeSet<Bytes32>,
    pub binds: BTreeSet<(AccountId, u32, Vec<u8>)>,
    pub unbonding: BTreeSet<(u64, AccountId, AccountId)>,
    pub slashed: BTreeSet<(AccountId, u64)>,
    pub slashed_ck: BTreeSet<(AccountId, u64)>,
    /// Delegation slots `(account, slot)` (§3.3c).
    pub delegs: BTreeSet<(AccountId, u8)>,
}

impl PartialEq for Dirty {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Dirty {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub params: Params,
    /// Blocks per epoch (§3.3): 2016 on mainnet; devnets use short epochs.
    pub epoch_len: u64,
    pub accounts: Vec<Account>,
    /// Pairs `(lower, higher)` that already made their first `EXCHANGE`, with their piggy bank (Q21).
    pub relations: BTreeMap<(AccountId, AccountId), Relation>,
    /// Public `id` (hash of the creation key) → index. Only accounts created with a key.
    pub by_id: BTreeMap<Bytes32, AccountId>,
    /// Deals with `deal_ref` (§4.1), to verify `EVASION_PROOF` (§8c.3).
    pub deals: BTreeMap<Bytes32, crate::identity::Deal>,
    /// Deferred `UNSTAKE` (§6): `(release height, account, of) → n`. Still locked (and slashable) until released.
    pub unbonding: BTreeMap<(u64, AccountId, AccountId), i64>,
    /// Double signatures already punished `(producer, height)`: one sanction per equivocation.
    pub slashed: BTreeSet<(AccountId, u64)>,
    /// BLS checkpoint double signatures already punished `(member, checkpoint height)` (§8b.6). Separate record from
    /// the one for blocks: a checkpoint equivocation and a block equivocation at the same height are different
    /// offences.
    pub slashed_ck: BTreeSet<(AccountId, u64)>,
    pub dirty: Dirty,
    /// Ablation switch (off by default): when true, `exchange` trades only an account's own self-ownership;
    /// received shares in other accounts stay with the holder.
    pub own_only: bool,
}

impl State {
    /// Genesis: a single activated account (id 0), owner of 100% of itself (§3.3).
    pub fn new(params: Params) -> Self {
        assert!((0..=X_SCALE).contains(&params.x_min), "x_min outside [0, 1]");
        let mut s = State {
            params,
            epoch_len: crate::EPOCH,
            accounts: Vec::new(),
            relations: BTreeMap::new(),
            by_id: BTreeMap::new(),
            deals: BTreeMap::new(),
            unbonding: BTreeMap::new(),
            slashed: BTreeSet::new(),
            slashed_ck: BTreeSet::new(),
            dirty: Dirty::default(),
            own_only: false,
        };
        let g = s.create_account();
        s.accounts[g as usize].activated = true;
        s
    }

    /// New account: born with `U` units of itself, not activated and without a reserve.
    pub fn create_account(&mut self) -> AccountId {
        self.create_account_with_reserve(0).expect("reserve 0 is always valid")
    }

    /// New account that freezes `reserve` units of its self-ownership forever (§3.4).
    pub fn create_account_with_reserve(&mut self, reserve: i64) -> Result<AccountId, Error> {
        if !(0..=self.params.reserve_max.min(U)).contains(&reserve) {
            return Err(Error::ReserveOutOfRange(reserve));
        }
        let id = self.accounts.len() as AccountId;
        let mut holdings = BTreeMap::new();
        holdings.insert(id, Holding { w: U, we: U, s: 0, r: reserve });
        self.accounts.push(Account { holdings, ..Default::default() });
        self.dirty.accounts.insert(id);
        self.dirty.holdings.insert((id, id));
        Ok(id)
    }

    /// The reserve can only go down: what is released returns to the free part of self-ownership.
    pub fn lower_reserve(&mut self, id: AccountId, new_reserve: i64) -> Result<(), Error> {
        self.check_id(id)?;
        // Without self-ownership there is no reserve (a reserve > 0 prevents the entry from disappearing).
        let cur = self.holding(id, id).r;
        if !(0..=cur).contains(&new_reserve) {
            return Err(Error::ReserveOutOfRange(new_reserve));
        }
        if let Some(h) = self.accounts[id as usize].holdings.get_mut(&id) {
            h.r = new_reserve;
            self.dirty.holdings.insert((id, id));
        }
        Ok(())
    }

    /// Returns and clears the change record.
    pub fn take_dirty(&mut self) -> Dirty {
        std::mem::take(&mut self.dirty)
    }

    pub fn len(&self) -> usize {
        self.accounts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }

    pub fn holding(&self, holder: AccountId, of: AccountId) -> Holding {
        self.accounts
            .get(holder as usize)
            .and_then(|a| a.holdings.get(&of).copied())
            .unwrap_or_default()
    }

    pub fn is_activated(&self, id: AccountId) -> bool {
        self.accounts.get(id as usize).is_some_and(|a| a.activated)
    }

    /// Non-zero entries of the whole matrix.
    pub fn nnz(&self) -> usize {
        self.accounts.iter().map(|a| a.holdings.len()).sum()
    }

    pub(crate) fn check_id(&self, id: AccountId) -> Result<(), Error> {
        if (id as usize) < self.accounts.len() { Ok(()) } else { Err(Error::UnknownAccount(id)) }
    }

    /// `EXCHANGE(A, B, x_a, x_b)` (§4.1–§4.2). Returns the number of entries touched (for the `k` of vsize).
    pub fn exchange(&mut self, a: AccountId, b: AccountId, x_a: i64, x_b: i64) -> Result<usize, Error> {
        self.check_id(a)?;
        self.check_id(b)?;
        if a == b {
            return Err(Error::SameAccount);
        }
        for x in [x_a, x_b] {
            if !(0..=X_SCALE).contains(&x) {
                return Err(Error::FractionOutOfRange(x));
            }
        }
        let key = (a.min(b), a.max(b));
        let new_relation = !self.relations.contains_key(&key);
        let x_min = if new_relation || !self.params.min_per_relation { self.params.x_min } else { 0 };
        let (ia, ib) = if a < b { (0, 1) } else { (1, 0) };
        let mut rel = self.relations.get(&key).copied().unwrap_or_default();
        rel.owed[ia] = (rel.owed[ia] + x_a.max(x_min)).min(X_SCALE);
        rel.owed[ib] = (rel.owed[ib] + x_b.max(x_min)).min(X_SCALE);

        // Piggy bank (Q21): each side transfers what it has accumulated only when it is enough to move at least one
        // portion of `θ` (or 1 unit if θ = 0) of its largest free holding; if not, it stays owed. Both portfolios are
        // taken before the exchange.
        let dust = self.params.dust_min;
        let mut ha = &self.accounts[a as usize].holdings;
        let mut hb = &self.accounts[b as usize].holdings;
        // When `own_only` is set, only self-ownership enters the exchange.
        let (own_a, own_b);
        if self.own_only {
            own_a = only_self(ha, a);
            own_b = only_self(hb, b);
            (ha, hb) = (&own_a, &own_b);
        }
        let out_a = if settles(ha, rel.owed[ia], dust) { take_fraction(ha, std::mem::take(&mut rel.owed[ia]), dust) } else { Vec::new() };
        let out_b = if settles(hb, rel.owed[ib], dust) { take_fraction(hb, std::mem::take(&mut rel.owed[ib]), dust) } else { Vec::new() };
        self.relations.insert(key, rel);
        self.dirty.relations.insert(key);
        let touched = out_a.len() + out_b.len();

        self.apply_out(a, &out_a);
        self.apply_out(b, &out_b);
        self.apply_in_endorsed(b, &out_a);
        self.apply_in_endorsed(a, &out_b);

        // Activation by endorsement (§3.3).
        if self.accounts[a as usize].activated || self.accounts[b as usize].activated {
            for x in [a, b] {
                if !self.accounts[x as usize].activated {
                    self.accounts[x as usize].activated = true;
                    self.dirty.accounts.insert(x);
                }
            }
        }
        Ok(touched)
    }

    /// `DONATE(A → C, j, n)` (§4.3–§4.4): C receives only `W`; A reduces `W` and `W_e` in proportion.
    pub fn donate(&mut self, from: AccountId, to: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(from)?;
        self.check_id(to)?;
        self.check_id(of)?;
        if from == to {
            return Err(Error::SameAccount);
        }
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(from, of);
        if h.free_w() < n {
            return Err(Error::InsufficientHolding { have: h.free_w(), want: n });
        }
        // n·we ≤ 10¹⁶: fits in i64. The floor remainder stays endorsed with the donor.
        let d_we = n * h.free_we() / h.free_w();
        self.apply_out(from, &[(of, Holding { w: n, we: d_we, s: 0, r: 0 })]);
        let e = self.accounts[to as usize].holdings.entry(of).or_default();
        e.w += n;
        self.dirty.holdings.insert((to, of));
        Ok(())
    }

    /// `STAKE`: locks `n` endorsed and free units of the holding in `of`.
    pub fn stake(&mut self, id: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(id, of);
        if h.free_we() < n {
            return Err(Error::InsufficientHolding { have: h.free_we(), want: n });
        }
        self.accounts[id as usize].holdings.get_mut(&of).expect("existing holding").s += n;
        self.dirty.holdings.insert((id, of));
        Ok(())
    }

    /// Releases `n` staked units at once. The chain does not use it directly: it goes through `request_unstake` (§6).
    pub fn unstake(&mut self, id: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(id, of);
        if h.s < n {
            return Err(Error::InsufficientHolding { have: h.s, want: n });
        }
        self.accounts[id as usize].holdings.get_mut(&of).expect("existing holding").s -= n;
        self.dirty.holdings.insert((id, of));
        Ok(())
    }

    /// Stake already committed in pending `UNSTAKE`s of `(id, of)`.
    pub fn unbonding_of(&self, id: AccountId, of: AccountId) -> i64 {
        self.unbonding.iter().filter(|(k, _)| k.1 == id && k.2 == of).map(|(_, n)| n).sum()
    }

    /// Deferred `UNSTAKE` (§6): what was requested stays locked for a full epoch and is released at `height +
    /// epoch_len`.
    pub fn request_unstake(&mut self, id: AccountId, of: AccountId, n: i64, height: u64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let free = self.holding(id, of).s - self.unbonding_of(id, of);
        if free < n {
            return Err(Error::InsufficientHolding { have: free, want: n });
        }
        let key = (height + self.epoch_len, id, of);
        *self.unbonding.entry(key).or_default() += n;
        self.dirty.unbonding.insert(key);
        Ok(())
    }

    /// Releases the `UNSTAKE`s that fall due up to `height` inclusive. If a slashing already took the stake, it
    /// releases whatever is left.
    pub fn release_unstakes(&mut self, height: u64) {
        let due: Vec<_> = self.unbonding.range(..(height + 1, 0, 0)).map(|(k, n)| (*k, *n)).collect();
        for (k, n) in due {
            self.unbonding.remove(&k);
            self.dirty.unbonding.insert(k);
            let n = n.min(self.holding(k.1, k.2).s);
            if n > 0 {
                self.unstake(k.1, k.2, n).expect("bounded by S");
            }
        }
    }

    /// Slashing for a block double signature (§6): everything staked by `producer` goes to `to`, once per `(producer,
    /// height)`.
    pub fn slash_equivocation(&mut self, producer: AccountId, height: u64, to: AccountId) -> Result<i64, Error> {
        self.slash_once(producer, height, to, false)
    }

    /// Slashing for a BLS checkpoint double signature (§8b.6): the same punishment as `slash_equivocation`, once per
    /// `(member, checkpoint height)`.
    pub fn slash_ck_equivocation(&mut self, signer: AccountId, height: u64, to: AccountId) -> Result<i64, Error> {
        self.slash_once(signer, height, to, true)
    }

    fn slash_once(&mut self, bad: AccountId, height: u64, to: AccountId, ck: bool) -> Result<i64, Error> {
        self.check_id(bad)?;
        let done = if ck { &self.slashed_ck } else { &self.slashed };
        if done.contains(&(bad, height)) {
            return Err(Error::AlreadySlashed);
        }
        let n = self.slash(bad, to)?;
        if ck {
            self.slashed_ck.insert((bad, height));
            self.dirty.slashed_ck.insert((bad, height));
        } else {
            self.slashed.insert((bad, height));
            self.dirty.slashed.insert((bad, height));
        }
        // What was on its way out was stake too: it went with the slashing.
        let pending: Vec<_> = self.unbonding.keys().filter(|k| k.1 == bad).copied().collect();
        for k in pending {
            self.unbonding.remove(&k);
            self.dirty.unbonding.insert(k);
        }
        Ok(n)
    }

    /// Slashing (§6): everything staked by `id` passes as an (unendorsed) donation to `to`. Returns the units moved.
    pub fn slash(&mut self, id: AccountId, to: AccountId) -> Result<i64, Error> {
        self.check_id(id)?;
        self.check_id(to)?;
        if id == to {
            return Err(Error::SameAccount);
        }
        let out: Vec<_> = self.accounts[id as usize]
            .holdings
            .iter()
            .filter(|(_, h)| h.s > 0)
            .map(|(&j, h)| (j, Holding { w: h.s, we: h.s, s: h.s, r: 0 }))
            .collect();
        self.apply_out(id, &out);
        let to_h = &mut self.accounts[to as usize].holdings;
        for &(j, d) in &out {
            to_h.entry(j).or_default().w += d.w;
            self.dirty.holdings.insert((to, j));
        }
        Ok(out.iter().map(|(_, d)| d.w).sum())
    }

    pub(crate) fn apply_out(&mut self, id: AccountId, out: &[(AccountId, Holding)]) {
        let holdings = &mut self.accounts[id as usize].holdings;
        for &(j, d) in out {
            self.dirty.holdings.insert((id, j));
            let h = holdings.get_mut(&j).expect("outflow from an existing holding");
            h.w -= d.w;
            h.we -= d.we;
            h.s -= d.s;
            if h.w == 0 {
                holdings.remove(&j);
            }
        }
    }

    /// What is received by exchange enters `W` and `W_e` in full.
    fn apply_in_endorsed(&mut self, id: AccountId, incoming: &[(AccountId, Holding)]) {
        let holdings = &mut self.accounts[id as usize].holdings;
        for &(j, d) in incoming {
            self.dirty.holdings.insert((id, j));
            let h = holdings.entry(j).or_default();
            h.w += d.w;
            h.we += d.w;
        }
    }

    /// Consensus invariants: `Σᵢ W[i][j] = U`, `0 ≤ S ≤ W_e ≤ W`, `W > 0` in every stored entry.
    pub fn check_invariants(&self) -> Result<(), Violation> {
        let n = self.accounts.len();
        let mut col = vec![0i64; n];
        for (i, acc) in self.accounts.iter().enumerate() {
            let holder = i as AccountId;
            for (&j, h) in &acc.holdings {
                if (j as usize) >= n {
                    return Err(Violation::DanglingReference { holder, of: j });
                }
                if h.w <= 0 || h.s < 0 {
                    return Err(Violation::NonPositive { holder, of: j });
                }
                if h.r < 0 || (h.r > 0 && j as usize != i) {
                    return Err(Violation::ReserveOutsideSelf { holder, of: j });
                }
                if h.we > h.w || h.s + h.r > h.we {
                    return Err(Violation::EndorsedExceedsTotal { holder, of: j });
                }
                col[j as usize] += h.w;
            }
        }
        for (&(lo, hi), r) in &self.relations {
            if lo >= hi || (hi as usize) >= n || r.owed.iter().any(|o| !(0..=X_SCALE).contains(o)) {
                return Err(Violation::BadRelation { lo, hi });
            }
        }
        match col.iter().position(|&s| s != U) {
            Some(j) => Err(Violation::Conservation { account: j as AccountId, sum: col[j] }),
            None => Ok(()),
        }
    }
}

/// Keeps only the account's self-ownership entry from its portfolio.
fn only_self(holdings: &BTreeMap<AccountId, Holding>, id: AccountId) -> BTreeMap<AccountId, Holding> {
    holdings.get(&id).map(|h| (id, *h)).into_iter().collect()
}

/// Is `x` enough to move at least one valid portion of the largest free holding?
fn settles(holdings: &BTreeMap<AccountId, Holding>, x: i64, dust: i64) -> bool {
    let max_free = holdings.values().map(Holding::free_w).max().unwrap_or(0);
    x > 0 && x * max_free / X_SCALE >= dust.max(1)
}

/// Fraction `x` of the free part (`W − S`) of each entry, with floor; the rest stays with the giver. `W_e` goes down
/// by the same fraction of its free part: `⌊x·W⌋ − ⌊x·W_e⌋ ≤ W − W_e`, so `W_e ≤ W` still holds.
fn take_fraction(holdings: &BTreeMap<AccountId, Holding>, x: i64, dust: i64) -> Vec<(AccountId, Holding)> {
    holdings
        .iter()
        .filter_map(|(&j, h)| {
            let w = x * h.free_w() / X_SCALE;
            if w == 0 || w < dust {
                return None;
            }
            if h.free_w() - w < dust {
                return Some((j, Holding { w: h.free_w(), we: h.free_we(), s: 0, r: 0 }));
            }
            Some((j, Holding { w, we: x * h.free_we() / X_SCALE, s: 0, r: 0 }))
        })
        .collect()
}

use std::collections::BTreeMap;

use crate::{AccountId, State, U};

/// Owners per account: column `W[·][j]` without self-ownership.
pub struct OwnersIndex {
    owners: Vec<Vec<(AccountId, i64)>>,
}

impl OwnersIndex {
    pub fn build(state: &State) -> Self {
        let n = state.len();
        let mut owners = vec![Vec::new(); n];
        for (i, acc) in state.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                if j as usize != i {
                    owners[j as usize].push((i as AccountId, h.w));
                }
            }
        }
        OwnersIndex { owners }
    }
}

/// Debt per account for garnishment of the flow (§8c.5 point 4b), in the same units as the cascade's `amount`.
/// Accounts without debt do not appear. See `State::debts` and Q28 on which unit is used.
pub type Debts = BTreeMap<AccountId, u128>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CascadeResult {
    /// What each account keeps in the end (its self-ownership plus the floor remainders).
    pub kept: BTreeMap<AccountId, u64>,
    /// Payments below the dust threshold: they stay owed (§8b.2) and do not move in this round.
    pub dust_owed: u64,
    /// Amount still circulating when `max_hops` runs out (cycles without self-ownership, Q9).
    pub in_flight: u64,
    pub hops: usize,
    /// Debt paid by garnishment in this cascade, per debtor (§8c.5 point 4b). Empty without debts.
    pub embargoed: BTreeMap<AccountId, u128>,
}

/// Distribution of §8b.2: an income `amount` (smallest units of the rail) entering `A` is distributed according to
/// `W[·][A]/U`, and each payment received is distributed again in the same way. Floor remainders stay with whoever
/// distributes. Conserves: `Σ kept + dust_owed + in_flight = amount`.
pub fn cascade(idx: &OwnersIndex, a: AccountId, amount: u64, dust: u64, max_hops: usize) -> CascadeResult {
    cascade_embargo(idx, &mut Debts::new(), a, amount, dust, max_hops)
}

/// Cascade with garnishment of the flow (§8c.5 point 4b, Q28). If an owner `k` is due its part `m` and `debts[k] >
/// 0`, `min(m, debts[k])` is garnished: it is distributed among the owners of `k` in proportion to `W[·][k]` (without
/// `W[k][k]`) and deducted from `debts[k]`. What is left reaches `k` and is distributed as usual.
///
/// - What is garnished reaches the owners of `k` like any other part, on the next hop: if one of them is also in
///   debt, it is garnished too (a cascade of garnishments, which counts hops against `max_hops`).
/// - The own income of `a` (what enters its distribution address) is not garnished: garnishment only touches what an
///   account receives as an owner.
/// - The debt goes down by everything that is garnished (`min(debt, what arrives)`): dust stays owed to the
///   creditors, and the floor remainders of the garnished distribution go to the largest owner of `k` (they do not
///   stay with `k`, unlike in the normal cascade: otherwise a small debt with several owners would never be settled).
/// - If `k` has no owners, there is nobody to redirect to: it receives everything and the debt does not change.
///
/// `debts` is updated in place and what was paid is left in `embargoed`. Without debts it is identical to `cascade`.
/// Conserves the same as `cascade`.
pub fn cascade_embargo(
    idx: &OwnersIndex,
    debts: &mut Debts,
    a: AccountId,
    amount: u64,
    dust: u64,
    max_hops: usize,
) -> CascadeResult {
    let mut res = CascadeResult::default();
    // Parts that reach an account as an owner (subject to garnishment). The initial income of `a` enters separately.
    let mut arrivals: BTreeMap<AccountId, u64> = BTreeMap::new();
    let mut income: BTreeMap<AccountId, u64> = BTreeMap::new();
    if amount > 0 {
        income.insert(a, amount);
    }
    while !(income.is_empty() && arrivals.is_empty()) && res.hops < max_hops {
        res.hops += 1;
        let mut next: BTreeMap<AccountId, u64> = BTreeMap::new();
        // 1. Garnishment: what reaches a debtor is redirected to its owners until the debt is settled.
        for (k, m) in arrivals {
            let rest = m - embargo(idx, debts, k, m, dust, &mut next, &mut res);
            if rest > 0 {
                *income.entry(k).or_default() += rest;
            }
        }
        // 2. Normal distribution of §8b.2.
        for (i, m) in income {
            let paid = split(&idx.owners[i as usize], m, U as u128, dust, &mut next, &mut res.dust_owed);
            *res.kept.entry(i).or_default() += m - paid;
        }
        income = BTreeMap::new();
        arrivals = next;
    }
    res.in_flight = arrivals.values().sum::<u64>() + income.values().sum::<u64>();
    res
}

/// Garnishes up to `m` of the debt of `k` and distributes it among its owners. Returns the amount redirected.
fn embargo(
    idx: &OwnersIndex,
    debts: &mut Debts,
    k: AccountId,
    m: u64,
    dust: u64,
    next: &mut BTreeMap<AccountId, u64>,
    res: &mut CascadeResult,
) -> u64 {
    let Some(debt) = debts.get_mut(&k) else { return 0 };
    let owners = &idx.owners[k as usize];
    let owned: u128 = owners.iter().map(|o| o.1 as u128).sum();
    if *debt == 0 || owned == 0 {
        return 0;
    }
    let pay = (*debt).min(m as u128) as u64;
    let mut paid = split(owners, pay, owned, dust, next, &mut res.dust_owed);
    // Floor remainders: to the largest owner (for equal `w`, the one with the lowest index), so the debt goes down by
    // everything garnished. Without this, a debt smaller than the number of owners (e.g. 1 with three owners: floor 0
    // for all) is never settled and the garnishment stays active forever (found with `dl-tx`, NODE_PLAN §9 #1).
    let rest = pay - paid;
    if rest > 0 {
        let &(top, _) = owners.iter().max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0))).expect("owned > 0");
        if rest < dust {
            res.dust_owed += rest;
        } else {
            *next.entry(top).or_default() += rest;
        }
        paid = pay;
    }
    *debt -= paid as u128;
    if *debt == 0 {
        debts.remove(&k);
    }
    if paid > 0 {
        *res.embargoed.entry(k).or_default() += paid as u128;
    }
    paid
}

/// Distributes `m` among `owners` according to `w / denom` with floor. Parts below `dust` stay owed. Returns the
/// total distributed (the floor remainder stays with whoever distributes).
fn split(
    owners: &[(AccountId, i64)],
    m: u64,
    denom: u128,
    dust: u64,
    next: &mut BTreeMap<AccountId, u64>,
    dust_owed: &mut u64,
) -> u64 {
    let mut paid = 0u64;
    for &(k, w) in owners {
        // m ≤ ~10¹⁰ (rails in sats), w ≤ 10⁸: u128 avoids overflow with large amounts.
        let share = (m as u128 * w as u128 / denom) as u64;
        if share == 0 {
            continue;
        }
        paid += share;
        if share < dust {
            *dust_owed += share;
        } else {
            *next.entry(k).or_default() += share;
        }
    }
    paid
}

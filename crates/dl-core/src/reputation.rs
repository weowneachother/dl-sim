use crate::State;

/// Fixed-point reputation: the sum over all accounts is `REP_SCALE` (= 1.0).
pub type Rep = u64;
pub const REP_SCALE: Rep = 1_000_000_000_000_000;

/// `d = 0.85` as an integer fraction.
const D_NUM: u128 = 85;
const D_DEN: u128 = 100;
pub const ITERATIONS: usize = 32;

/// Teleport vector `s` (§3.3). Consensus uses `GenesisPortfolio`; the rest is for experiments (phase 3).
pub enum Teleport<'a> {
    /// Consensus rule (Q24): proportional to the endorsed portfolio of genesis, without genesis itself.
    GenesisPortfolio,
    /// Uniform over the activated accounts (previous rule; N Sybils capture `N/(n+N)`).
    Activated,
    /// Proportional to given weights (for example, only genesis: TrustRank).
    Weights(&'a [u64]),
}

/// `r = (1 − d)·s + d·Mᵀr` (§3.3), with `M[i][j] = W_e[i][j] / Σ_{k≠i} W_e[i][k]`.
///
/// `s` is the endorsed portfolio of genesis (Q24). The mass of accounts without outgoing endorsement (empty rows of
/// `M`) goes back to `s`, as in PageRank, so that `Σr` does not leak. Only integers and a fixed iteration order: the
/// result is bit-for-bit identical on every node.
pub fn reputation(state: &State) -> Vec<Rep> {
    reputation_with(state, Teleport::GenesisPortfolio, true)
}

/// Experimental variant: `teleport` chooses `s`; with `endorsed_only = false`, `M` uses `W` instead of `W_e` (without
/// the rule of §4.4), to measure what that rule neutralizes.
pub fn reputation_with(state: &State, teleport: Teleport, endorsed_only: bool) -> Vec<Rep> {
    let n = state.len();
    let s: Vec<u128> = match teleport {
        Teleport::GenesisPortfolio => {
            let mut s = vec![0u128; n];
            if let Some(g) = state.accounts.first() {
                for (&j, h) in &g.holdings {
                    if j != 0 {
                        s[j as usize] = h.we as u128;
                    }
                }
            }
            // Bootstrap: while genesis has nobody in its portfolio, the seed is genesis itself.
            if s.iter().all(|&x| x == 0) && n > 0 {
                s[0] = 1;
            }
            s
        }
        Teleport::Activated => (0..n).map(|i| state.accounts[i].activated as u128).collect(),
        Teleport::Weights(w) => (0..n).map(|i| w.get(i).copied().unwrap_or(0) as u128).collect(),
    };
    let s_total: u128 = s.iter().sum();
    if s_total == 0 {
        return vec![0; n];
    }
    let scale = REP_SCALE as u128;
    let weight = |h: &crate::Holding| if endorsed_only { h.we } else { h.w } as u128;

    // Denominator per row, excluding self-ownership.
    let denom: Vec<u128> = state
        .accounts
        .iter()
        .enumerate()
        .map(|(i, a)| a.holdings.iter().filter(|(j, _)| **j as usize != i).map(|(_, h)| weight(h)).sum())
        .collect();

    let mut r: Vec<u128> = s.iter().map(|&si| scale * si / s_total).collect();
    let mut flow = vec![0u128; n];
    for _ in 0..ITERATIONS {
        flow.iter_mut().for_each(|f| *f = 0);
        let mut dangling = 0u128;
        for (i, acc) in state.accounts.iter().enumerate() {
            if r[i] == 0 {
                continue;
            }
            if denom[i] == 0 {
                dangling += r[i];
                continue;
            }
            for (&j, h) in &acc.holdings {
                let wj = weight(h);
                if j as usize != i && wj > 0 {
                    // r ≤ 10¹⁵, w ≤ 10⁸: the product fits comfortably in u128.
                    flow[j as usize] += r[i] * wj / denom[i];
                }
            }
        }
        let mass = (D_DEN - D_NUM) * scale + D_NUM * dangling;
        for j in 0..n {
            r[j] = D_NUM * flow[j] / D_DEN + mass * s[j] / s_total / D_DEN;
        }
    }
    r.into_iter().map(|x| x as Rep).collect()
}

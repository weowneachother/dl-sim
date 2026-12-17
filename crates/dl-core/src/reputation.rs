use crate::State;

/// Reputación en punto fijo: la suma de todas las cuentas es `REP_SCALE` (= 1.0).
pub type Rep = u64;
pub const REP_SCALE: Rep = 1_000_000_000_000_000;

/// `d = 0.85` como fracción entera.
const D_NUM: u128 = 85;
const D_DEN: u128 = 100;
pub const ITERATIONS: usize = 32;

/// Vector de teletransporte `s` (§3.3). El consenso usa `Activated`; el resto es experimental (fase 3).
pub enum Teleport<'a> {
    /// Regla de consenso (Q24): proporcional a la cartera avalada de la génesis, sin la génesis misma.
    GenesisPortfolio,
    /// Uniforme sobre las cuentas activadas (regla anterior; N Sybils capturan `N/(n+N)`).
    Activated,
    /// Proporcional a pesos dados (por ejemplo, solo la génesis: TrustRank).
    Weights(&'a [u64]),
}

/// `r = (1 − d)·s + d·Mᵀr` (§3.3), con `M[i][j] = W_e[i][j] / Σ_{k≠i} W_e[i][k]`.
///
/// `s` es la cartera avalada de la génesis (Q24). La masa de las cuentas sin aval saliente
/// (filas vacías de `M`) vuelve a `s`, como en PageRank, para que `Σr` no se fugue.
/// Solo enteros y orden de iteración fijo: el resultado es idéntico bit a bit en todo nodo.
pub fn reputation(state: &State) -> Vec<Rep> {
    reputation_with(state, Teleport::GenesisPortfolio, true)
}

/// Variante experimental: `teleport` elige `s`; con `endorsed_only = false`, `M` usa `W` en vez de `W_e`
/// (sin la regla de §4.4), para medir qué neutraliza esa regla.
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
            // Arranque: mientras la génesis no tenga a nadie en cartera, la semilla es ella misma.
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

    // Denominador por fila, excluyendo autopropiedad.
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
                    // r ≤ 10¹⁵, w ≤ 10⁸: el producto cabe holgado en u128.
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

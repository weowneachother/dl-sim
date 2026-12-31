//! Income cascade in floating point and inequality metrics.

use dl_core::{State, U};

/// Floating-point cascade distribution of all incomes at once: each account keeps its self-ownership and passes the
/// rest to its owners according to `W[·][j]`, until what circulates is < 10⁻⁹ of the total or the hops run out.
/// Accounts with `stops[i] == true` keep everything they receive from others instead of forwarding it.
pub(crate) fn cascade_all(s: &State, income: &[f64], max_hops: usize, stops: &[bool]) -> Vec<f64> {
    let n = s.len();
    let mut kept = vec![0.0f64; n];
    let mut f: Vec<f64> = (0..n).map(|i| income.get(i).copied().unwrap_or(0.0)).collect();
    let total: f64 = f.iter().sum();
    if total <= 0.0 {
        return kept;
    }
    let u = U as f64;
    for _ in 0..max_hops {
        let mut next = vec![0.0f64; n];
        // `holdings` is per holder: W[i][j] carries what enters j towards i.
        for (i, acc) in s.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                let fj = f[j as usize];
                if fj == 0.0 {
                    continue;
                }
                let share = fj * h.w as f64 / u;
                if j as usize == i || stops[i] {
                    kept[i] += share;
                } else {
                    next[i] += share;
                }
            }
        }
        f = next;
        if f.iter().sum::<f64>() < total * 1e-9 {
            break;
        }
    }
    // What is still circulating stays where it is (cycles without self-ownership, Q9).
    for i in 0..n {
        kept[i] += f[i];
    }
    kept
}
/// Like `cascade_all` but separating the origin: `od[i·ns + s]` is what account i keeps of what entered through
/// accounts of source s (`src[j]`). The sum of each row is what `cascade_all` returns.
pub(crate) fn cascade_od(s: &State, income: &[f64], src: &[u8], ns: usize, max_hops: usize) -> Vec<f64> {
    let n = s.len();
    let mut kept = vec![0.0f64; n * ns];
    let mut f = vec![0.0f64; n * ns];
    let mut total = 0.0;
    for i in 0..n {
        let x = income.get(i).copied().unwrap_or(0.0);
        f[i * ns + src[i] as usize] += x;
        total += x;
    }
    if total <= 0.0 {
        return kept;
    }
    let u = U as f64;
    let mut live: Vec<bool> = (0..n).map(|j| f[j * ns..(j + 1) * ns].iter().any(|&x| x != 0.0)).collect();
    for _ in 0..max_hops {
        let mut next = vec![0.0f64; n * ns];
        for (i, acc) in s.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                let j = j as usize;
                if !live[j] {
                    continue;
                }
                let r = h.w as f64 / u;
                let dst = if j == i { &mut kept } else { &mut next };
                for sx in 0..ns {
                    dst[i * ns + sx] += f[j * ns + sx] * r;
                }
            }
        }
        f = next;
        let mut rest = 0.0;
        for j in 0..n {
            let sm: f64 = f[j * ns..(j + 1) * ns].iter().sum();
            live[j] = sm != 0.0;
            rest += sm;
        }
        if rest < total * 1e-9 {
            break;
        }
    }
    for i in 0..n * ns {
        kept[i] += f[i];
    }
    kept
}

pub(crate) fn gini(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    let n = x.len() as f64;
    let sum: f64 = x.iter().sum();
    if sum <= 0.0 {
        return 0.0;
    }
    let weighted: f64 = x.iter().enumerate().map(|(i, &xi)| (i as f64 + 1.0) * xi).sum();
    (2.0 * weighted) / (n * sum) - (n + 1.0) / n
}

pub(crate) fn median(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    x[x.len() / 2]
}

/// Inequality metrics (LITERATURA_DESIGUALDAD.md §b) on per capita income.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub gini: f64,
    /// Median over mean.
    pub median_mean: f64,
    /// Share of total income of the poorest 20%.
    pub bottom20: f64,
    pub bottom40: f64,
    pub top10: f64,
    pub top1: f64,
    /// `top10 / bottom40`.
    pub palma: f64,
    /// Atkinson index with ε = 1.
    pub atkinson: f64,
    pub theil: f64,
    /// Fraction of households below the poverty line.
    pub poverty: f64,
    pub mean: f64,
}

pub(crate) fn metrics(v: &[f64], pov_line: f64) -> Metrics {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    let n = x.len();
    let sum: f64 = x.iter().sum::<f64>().max(1e-9);
    let mean = sum / n as f64;
    let share = |a: f64, b: f64| x[(a * n as f64) as usize..((b * n as f64) as usize).min(n)].iter().sum::<f64>() / sum;
    let (b20, b40, t10, t1) = (share(0.0, 0.2), share(0.0, 0.4), share(0.9, 1.0), share(0.99, 1.0));
    // Atkinson ε=1: 1 − geometric mean / mean.
    let geo = (x.iter().map(|&y| y.max(1.0).ln()).sum::<f64>() / n as f64).exp();
    // Theil T.
    let theil = x.iter().filter(|&&y| y > 0.0).map(|&y| y / mean * (y / mean).ln()).sum::<f64>() / n as f64;
    let pov = x.iter().filter(|&&y| y < pov_line).count() as f64 / n as f64;
    Metrics {
        gini: gini(&x),
        median_mean: x[n / 2] / mean,
        bottom20: b20,
        bottom40: b40,
        top10: t10,
        top1: t1,
        palma: t10 / b40.max(1e-9),
        atkinson: 1.0 - geo / mean,
        theil,
        poverty: pov,
        mean,
    }
}

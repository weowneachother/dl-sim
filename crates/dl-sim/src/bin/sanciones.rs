//! Phase 5 (S9): do the sanctions of §8c.5 make evasion not worthwhile?
//!
//! Usage: `sanciones scenarios/sanciones.toml` → `runs/<name>/{evasion,errores}.csv`.
//! Model per seller and epoch (Q23: declared profit is distributed):
//! - each sale yields profit `m · ticket`; if it goes to the declared address, the owner keeps `σ` of it (their
//!   self-ownership) and the rest goes to their owners; if they collect it off the books (evade), they keep 100%.
//! - each evaded sale has a signed DL invoice, and the buyer reports it with probability `q` (§8c.3).
//! - sanction (§8c.5): each proven evasion stays active for `N` epochs; from the 2nd active one on, the k-th hands
//!   over `2^(k−2)%` of self-ownership (σ goes down by that fraction) to the owners and the reporter. Reputation is
//!   multiplied by `γ^active` (it is reported, it does not enter income).
//! - `count = "prueba"`: each proven invoice is one evasion (the original rule). `"epoca"`: all the proofs of one epoch
//!   count as a single one.
//! - `count = "multa:M"` (Q26): each proven invoice creates a debt `M · profit · (1 − σ)` (what the owners did not
//!   receive, multiplied); `"multa:inv_q"` uses `M = 1/q`. It is collected by transferring portfolio: first holdings
//!   in others, then self-ownership, valued at `value_epochs` epochs of their flow. What cannot be covered stays
//!   unpaid.

use std::{fs, io::Write, path::PathBuf};

use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scenario {
    name: String,
    seed: u64,
    runs: usize,
    epochs: usize,
    sigma0: f64,
    n_active: usize,
    gamma: f64,
    sellers: Vec<Seller>,
    q: Vec<f64>,
    evade: Vec<f64>,
    count: Vec<String>,
    /// Rate of invoices with a wrong `pay_to` due to honest error (not to evade).
    errors: Vec<f64>,
    /// Income from holdings in other accounts (cascade), as a fraction of own profit.
    #[serde(default)]
    holdings: Vec<f64>,
    /// Epochs of memory for repeat offences in "epoca_hist" mode.
    #[serde(default = "thirteen")]
    memory: usize,
    /// Epochs of flow used to value the portfolio when collecting a fine.
    #[serde(default = "twenty_six")]
    value_epochs: f64,
}

fn twenty_six() -> f64 {
    26.0
}

fn thirteen() -> usize {
    13
}

#[derive(Deserialize)]
struct Seller {
    kind: String,
    /// Sales per epoch (2016 blocks ≈ 2 weeks).
    sales: usize,
    ticket: f64,
    margin: f64,
}

struct Outcome {
    income: f64,
    sigma: f64,
    proofs: f64,
    rep: f64,
}

fn binomial(rng: &mut ChaCha8Rng, n: usize, p: f64) -> usize {
    if p <= 0.0 || n == 0 {
        return 0;
    }
    (0..n).filter(|_| rng.random::<f64>() < p).count()
}

/// One lifetime of `epochs` epochs evading the fraction `e` of sales. Modes: "prueba" and "epoca" sanction only
/// self-ownership; "epoca_hist" counts one evasion per epoch with a memory of `memory` epochs and sanctions **the
/// whole portfolio** (self-ownership and holdings in others).
fn life(rng: &mut ChaCha8Rng, sc: &Scenario, s: &Seller, q: f64, e: f64, mode: &str, h: f64) -> Outcome {
    let fine = mode.strip_prefix("multa:").map(|m| if m == "inv_q" { 1.0 / q } else { m.parse::<f64>().unwrap() });
    let per_epoch = mode != "prueba";
    let whole = mode == "epoca_hist";
    let memory = if whole { sc.memory } else { sc.n_active };
    let mut sigma = sc.sigma0;
    let mut pi = 1.0; // fraction it keeps of its holdings in others
    let mut active: Vec<usize> = Vec::new(); // epoch in which each active evasion was proven
    let (mut income, mut proofs, mut rep_sum) = (0.0, 0.0, 0.0);
    let profit = s.margin * s.ticket;
    let base = s.sales as f64 * profit * sc.value_epochs;
    let mut debt = 0.0;
    for t in 0..sc.epochs {
        active.retain(|&at| t < at + memory);
        let evaded = binomial(rng, s.sales, e);
        income += (s.sales - evaded) as f64 * profit * sigma + evaded as f64 * profit + h * s.sales as f64 * profit * pi;
        let caught = binomial(rng, evaded, q);
        proofs += caught as f64;
        if let Some(m) = fine {
            debt += m * caught as f64 * profit * (1.0 - sigma);
            let take = debt.min(h * base * pi);
            if h > 0.0 {
                pi -= take / (h * base);
            }
            debt -= take;
            let take = debt.min(sigma * (1.0 - e) * base);
            if e < 1.0 {
                sigma -= take / ((1.0 - e) * base);
            }
            debt -= take;
            if caught > 0 {
                active.push(t);
            }
            rep_sum += sc.gamma.powi(active.iter().filter(|&&at| t < at + sc.n_active).count() as i32);
            continue;
        }
        let new = if per_epoch { caught.min(1) } else { caught };
        for _ in 0..new {
            active.push(t);
            let k = active.len();
            if k >= 2 {
                let frac = (2f64.powi(k as i32 - 2) / 100.0).min(1.0);
                sigma *= 1.0 - frac;
                if whole {
                    pi *= 1.0 - frac;
                }
            }
        }
        rep_sum += sc.gamma.powi(active.iter().filter(|&&at| t < at + sc.n_active).count() as i32);
    }
    Outcome { income, sigma, proofs, rep: rep_sum / sc.epochs as f64 }
}

const HELP: &str = r#"sanciones — do the sanctions make evasion not worthwhile? (Phase 5, S9)

Usage: sanciones <scenario.toml>

Arguments:
  <scenario.toml>  Path to the TOML scenario file.

Writes:
  runs/<name>/evasion.csv
  runs/<name>/errores.csv

Options:
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    let path = dl_sim::scenario_path(HELP);
    let sc: Scenario = dl_sim::load_scenario(&path);
    let dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&dir).unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed);

    // Deliberate evasion: the owner's income relative to never evading.
    let mut out = fs::File::create(dir.join("evasion.csv")).unwrap();
    writeln!(out, "count,holdings,seller,q,evade,income_rel,sigma_end,proofs,rep_mean").unwrap();
    let hs = if sc.holdings.is_empty() { vec![0.0] } else { sc.holdings.clone() };
    for count in &sc.count {
      for &h in &hs {
        for s in &sc.sellers {
            for &q in &sc.q {
                let honest = life(&mut rng, &sc, s, q, 0.0, count, h).income;
                for &e in &sc.evade {
                    let mut acc = (0.0, 0.0, 0.0, 0.0);
                    for _ in 0..sc.runs {
                        let o = life(&mut rng, &sc, s, q, e, count, h);
                        acc = (acc.0 + o.income, acc.1 + o.sigma, acc.2 + o.proofs, acc.3 + o.rep);
                    }
                    let k = sc.runs as f64;
                    writeln!(
                        out,
                        "{count},{h},{},{q},{e},{:.4},{:.4},{:.2},{:.4}",
                        s.kind,
                        acc.0 / k / honest,
                        acc.1 / k,
                        acc.2 / k,
                        acc.3 / k
                    )
                    .unwrap();
                }
            }
        }
      }
    }

    // Honest errors: invoices with a wrong `pay_to`, reported at the highest q.
    let mut out = fs::File::create(dir.join("errores.csv")).unwrap();
    writeln!(out, "count,seller,error_rate,q,sigma_end,proofs,income_rel").unwrap();
    let q = sc.q.iter().copied().fold(0.0, f64::max);
    for count in &sc.count {
        for s in &sc.sellers {
            for &err in &sc.errors {
                let honest = life(&mut rng, &sc, s, q, 0.0, count, 0.0).income;
                let (mut sig, mut pr, mut inc) = (0.0, 0.0, 0.0);
                for _ in 0..sc.runs {
                    // An error behaves like an "evaded" sale that the seller did not intend.
                    let o = life(&mut rng, &sc, s, q, err, count, 0.0);
                    sig += o.sigma;
                    pr += o.proofs;
                    inc += o.income;
                }
                let k = sc.runs as f64;
                writeln!(out, "{count},{},{err},{q},{:.4},{:.2},{:.4}", s.kind, sig / k, pr / k, inc / k / honest).unwrap();
            }
        }
    }
    println!("done");
}

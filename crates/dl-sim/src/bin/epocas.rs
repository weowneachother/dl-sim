//! Phase 3b (Q24): teleport `s` across epochs.
//!
//! Usage: `epocas scenarios/epocas.toml` → `runs/<name>/epocas.csv`, one row per epoch and policy. The honest network
//! grows by epochs; at `attack_epoch` the attacker (median reputation) sets up a Sybil farm. Policies for `s`:
//! "uniforme" (activated accounts, the old rule), "genesis" (fixed TrustRank), "genesis_cartera" (endorsed portfolio of
//! genesis, the consensus rule), "previa" (`s_t = r_{t−1}`, starting at genesis) and "previa_mixta" (a mix with it).

use std::{fs, io::Write, path::PathBuf};

use dl_core::{reputation_with, AccountId, Params, Rep, State, Teleport, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scenario {
    name: String,
    seed: u64,
    epochs: usize,
    new_per_epoch: usize,
    ba_m: usize,
    /// Deals between neighbours per existing account and epoch.
    p2p_per_node_epoch: f64,
    x_min: f64,
    dust_min: i64,
    attack_epoch: usize,
    sybils: usize,
}

fn to_x(f: f64) -> i64 {
    (f * X_SCALE as f64).round() as i64
}

fn gini(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    let n = x.len() as f64;
    let sum: f64 = x.iter().sum();
    let weighted: f64 = x.iter().enumerate().map(|(i, &xi)| (i as f64 + 1.0) * xi).sum();
    (2.0 * weighted) / (n * sum) - (n + 1.0) / n
}

fn top_share(v: &[f64], p: f64) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(|a, b| b.total_cmp(a));
    let k = ((x.len() as f64) * p).ceil() as usize;
    x[..k].iter().sum::<f64>() / x.iter().sum::<f64>()
}

fn run(sc: &Scenario, policy: &str, out: &mut fs::File) {
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed);
    let mut s = State::new(Params { x_min: to_x(sc.x_min), dust_min: sc.dust_min, min_per_relation: true, reserve_max: U / 2 });
    let mut ends: Vec<AccountId> = vec![0];
    let mut honest: Vec<AccountId> = vec![0];
    let mut group: Vec<AccountId> = Vec::new();
    let mut prev: Vec<Rep> = vec![1]; // epoch 0: everything in genesis
    for epoch in 1..=sc.epochs {
        let born = s.len() as AccountId;
        for _ in 0..sc.new_per_epoch {
            let a = s.create_account();
            let mut targets = Vec::new();
            while targets.len() < sc.ba_m.min(a as usize) {
                let t = ends[rng.random_range(0..ends.len())];
                if !targets.contains(&t) {
                    targets.push(t);
                }
            }
            for t in targets {
                s.exchange(a, t, 0, 0).unwrap();
                ends.push(t);
                ends.push(a);
            }
            honest.push(a);
        }
        let p2p = (honest.len() as f64 * sc.p2p_per_node_epoch) as usize;
        for _ in 0..p2p {
            let i = rng.random_range(1..honest.len());
            let j = (i + rng.random_range(1..=5)) % honest.len();
            let x = |rng: &mut ChaCha8Rng| to_x(10f64.powf(rng.random_range(-4.0..-2.0)));
            let (xa, xb) = (x(&mut rng), x(&mut rng));
            s.exchange(honest[i], honest[j], xa, xb).unwrap();
        }
        if epoch == sc.attack_epoch {
            let mut by_rep: Vec<AccountId> = honest[1..].to_vec();
            by_rep.sort_by_key(|&i| prev.get(i as usize).copied().unwrap_or(0));
            let attacker = by_rep[by_rep.len() / 2];
            group.push(attacker);
            let first = s.len() as AccountId;
            for _ in 0..sc.sybils {
                let y = s.create_account();
                s.exchange(attacker, y, 0, 0).unwrap();
                group.push(y);
            }
            for i in 0..sc.sybils as AccountId {
                for k in 1..=4 {
                    let j = (i + k) % sc.sybils as AccountId;
                    if j != i {
                        s.exchange(first + i, first + j, 0, 0).unwrap();
                    }
                }
            }
        }
        let n = s.len();
        let r = match policy {
            "uniforme" => reputation_with(&s, Teleport::Activated, true),
            "genesis" => {
                let mut g = vec![0u64; n];
                g[0] = 1;
                reputation_with(&s, Teleport::Weights(&g), true)
            }
            "genesis_cartera" | "consenso" => {
                // The seed enters through the endorsed portfolio of genesis, not through genesis itself.
                let mut g = vec![0u64; n];
                for (&j, h) in &s.accounts[0].holdings {
                    if j != 0 {
                        g[j as usize] = h.we as u64;
                    }
                }
                reputation_with(&s, Teleport::Weights(&g), true)
            }
            "previa_mixta" => {
                // Half r_{t−1}, half genesis: the fixed part drains the traps.
                let total: u128 = prev.iter().map(|&x| x as u128).sum();
                let mut g: Vec<u64> = (0..n).map(|i| (prev.get(i).copied().unwrap_or(0) as u128 * 1_000_000_000 / total.max(1)) as u64).collect();
                g[0] += 1_000_000_000;
                reputation_with(&s, Teleport::Weights(&g), true)
            }
            _ => reputation_with(&s, Teleport::Weights(&prev), true),
        };
        let rf: Vec<f64> = r.iter().map(|&x| x as f64).collect();
        let total: f64 = rf.iter().sum();
        let hon: Vec<f64> = honest.iter().map(|&i| rf[i as usize]).collect();
        let group_share = group.iter().map(|&g| rf[g as usize]).sum::<f64>() / total;
        // Newcomers: mean reputation of the honest accounts born in this epoch vs. the honest mean.
        let new: Vec<f64> = (born..born + sc.new_per_epoch as AccountId).map(|i| rf[i as usize]).collect();
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        // Nakamoto coefficient: minimum number of accounts that together hold 1/3 of the PoP weight (all lock their
        // endorsed portfolio).
        let mut pop: Vec<f64> = s
            .accounts
            .iter()
            .map(|a| a.holdings.iter().map(|(&j, h)| h.we as f64 * rf[j as usize]).sum::<f64>())
            .collect();
        pop.sort_unstable_by(|a, b| b.total_cmp(a));
        let pop_total: f64 = pop.iter().sum();
        let mut acc = 0.0;
        let nakamoto = pop.iter().take_while(|&&w| {
            let before = acc;
            acc += w;
            before < pop_total / 3.0
        }).count();
        let zero = hon.iter().filter(|&&x| x == 0.0).count() as f64 / hon.len() as f64;
        writeln!(
            out,
            "{policy},{epoch},{n},{:.6},{:.4},{:.4},{:.6},{:.4},{zero:.4},{nakamoto}",
            group_share,
            gini(&hon),
            top_share(&hon, 0.01),
            rf[0] / total,
            mean(&new) / mean(&hon),
        )
        .unwrap();
        prev = r;
    }
    s.check_invariants().unwrap();
    println!("{policy} done");
}

const HELP: &str = r#"epocas — teleport s across epochs (Phase 3b, Q24)

Usage: epocas <scenario.toml>

Arguments:
  <scenario.toml>  Path to the TOML scenario file.

Writes:
  runs/<name>/epocas.csv

Options:
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    let path = dl_sim::scenario_path(HELP);
    let sc: Scenario = dl_sim::load_scenario(&path);
    let dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&dir).unwrap();
    let mut out = fs::File::create(dir.join("epocas.csv")).unwrap();
    writeln!(out, "policy,epoch,n,sybil_share,gini_honest,top1_honest,genesis_share,newcomer_rel,frac_zero,nakamoto").unwrap();
    for policy in ["uniforme", "genesis", "genesis_cartera", "previa", "previa_mixta"] {
        run(&sc, policy, &mut out);
    }
}

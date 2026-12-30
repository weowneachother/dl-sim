//! Phase 3 (SIMULATOR.md): S5 Sybil, S6 donation attack, S7 cost of reputation.
//!
//! Usage: `reputacion scenarios/reputacion.toml` → `runs/<name>/{sybil,donacion,costo}.csv`. Honest network:
//! preferential (each new account forms relationships with `ba_m` existing ones) plus deals between neighbours with
//! small `x`. Minimum per relationship, θ = 10⁴ (DESIGN.md §4.2).

use std::{fs, io::Write, path::PathBuf, time::Instant};

use dl_core::{reputation_with, AccountId, Params, Rep, State, Teleport, REP_SCALE, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scenario {
    name: String,
    seed: u64,
    n: usize,
    ba_m: usize,
    /// Deals between neighbours per account, with `x` log-uniform in [10⁻⁴, 10⁻²].
    p2p_per_node: usize,
    x_min: f64,
    dust_min: i64,
    sybils: Vec<usize>,
    donors: Vec<usize>,
    cost_n: Vec<usize>,
}

fn to_x(f: f64) -> i64 {
    (f * X_SCALE as f64).round() as i64
}

fn honest(sc: &Scenario, n: usize, p2p_per_node: usize) -> State {
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed);
    let mut s = State::new(Params { x_min: to_x(sc.x_min), dust_min: sc.dust_min, min_per_relation: true, reserve_max: U / 2 });
    // List of edge endpoints: choosing uniformly from here is choosing in proportion to degree.
    let mut ends: Vec<AccountId> = vec![0];
    for _ in 1..n {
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
    }
    for _ in 0..n * p2p_per_node {
        let a = rng.random_range(1..n as AccountId);
        let off = rng.random_range(1..=5) as AccountId;
        let b = (a + off) % n as AccountId;
        let x = |rng: &mut ChaCha8Rng| to_x(10f64.powf(rng.random_range(-4.0..-2.0)));
        let (xa, xb) = (x(&mut rng), x(&mut rng));
        s.exchange(a, b, xa, xb).unwrap();
    }
    s
}

/// PoP weight if each account locks its whole endorsed portfolio: `Σⱼ W_e[i][j] · r_j` (§6).
fn pop_weight(s: &State, r: &[Rep]) -> Vec<f64> {
    s.accounts
        .iter()
        .map(|a| a.holdings.iter().map(|(&j, h)| h.we as f64 / U as f64 * r[j as usize] as f64 / REP_SCALE as f64).sum())
        .collect()
}

fn share(v: &[f64], group: &[AccountId]) -> f64 {
    group.iter().map(|&g| v[g as usize]).sum::<f64>() / v.iter().sum::<f64>()
}

fn teleports(n_total: usize) -> Vec<(&'static str, Vec<u64>)> {
    // "uniforme": the original rule, refuted by this experiment. "genesis": TrustRank with the seed at account 0.
    // Consensus today uses `Teleport::GenesisPortfolio` (see `dl_core::reputation`).
    let mut g = vec![0u64; n_total];
    g[0] = 1;
    vec![("uniforme", Vec::new()), ("genesis", g)]
}

fn rep(s: &State, name: &str, w: &[u64], endorsed: bool) -> Vec<Rep> {
    let t = if name == "uniforme" { Teleport::Activated } else { Teleport::Weights(w) };
    reputation_with(s, t, endorsed)
}

const HELP: &str = r#"reputacion — S5 Sybil, S6 donation attack, S7 cost of reputation

Usage: reputacion <scenario.toml>

Arguments:
  <scenario.toml>  Path to the TOML scenario file.

Writes:
  runs/<name>/sybil.csv
  runs/<name>/donacion.csv
  runs/<name>/costo.csv

Options:
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    let path = dl_sim::scenario_path(HELP);
    let sc: Scenario = dl_sim::load_scenario(&path);
    let dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&dir).unwrap();
    let base = honest(&sc, sc.n, sc.p2p_per_node);
    base.check_invariants().unwrap();

    // Attacker: the honest account with median reputation. Hub: the one with the highest reputation (bought
    // endorsement).
    let r0 = rep(&base, "uniforme", &[], true);
    let mut order: Vec<usize> = (1..sc.n).collect();
    order.sort_by_key(|&i| r0[i]);
    let attacker = order[order.len() / 2] as AccountId;
    let hub = *order.last().unwrap() as AccountId;

    // S5: Sybil farms.
    let mut out = fs::File::create(dir.join("sybil.csv")).unwrap();
    writeln!(out, "attack,teleport,sybils,group_rep_share,group_pop_share,attacker_rep_x,group_units_held_by_honest").unwrap();
    for attack in ["estrella", "granja", "granja_aval"] {
        for &n_syb in &sc.sybils {
            let mut s = base.clone();
            if attack == "granja_aval" {
                // The attacker obtains (buys) a relationship with the hub of highest reputation.
                s.exchange(attacker, hub, 0, 0).unwrap();
            }
            let first = s.len() as AccountId;
            let mut group = vec![attacker];
            for _ in 0..n_syb {
                let y = s.create_account();
                s.exchange(attacker, y, 0, 0).unwrap();
                group.push(y);
            }
            if attack != "estrella" && n_syb > 1 {
                // Dense ring among Sybils (k = 4) to trap the reputation inside the group.
                for i in 0..n_syb as AccountId {
                    for k in 1..=4 {
                        let j = (i + k) % n_syb as AccountId;
                        if j != i {
                            s.exchange(first + i, first + j, 0, 0).unwrap();
                        }
                    }
                }
            }
            s.check_invariants().unwrap();
            // How much of the group ended up in honest hands: the real ownership given away.
            let held: f64 = (0..s.len())
                .filter(|i| !group.contains(&(*i as AccountId)))
                .map(|i| group.iter().map(|&g| s.holding(i as AccountId, g).w as f64).sum::<f64>())
                .sum::<f64>()
                / (group.len() as f64 * U as f64);
            for (tname, w) in teleports(s.len()) {
                let r = rep(&s, tname, &w, true);
                let rf: Vec<f64> = r.iter().map(|&x| x as f64).collect();
                let pop = pop_weight(&s, &r);
                let r_base = rep(&base, tname, &teleports(base.len()).into_iter().find(|t| t.0 == tname).unwrap().1, true);
                writeln!(
                    out,
                    "{attack},{tname},{n_syb},{:.6},{:.6},{:.3},{held:.6}",
                    share(&rf, &group),
                    share(&pop, &group),
                    r[attacker as usize] as f64 / r_base[attacker as usize].max(1) as f64
                )
                .unwrap();
            }
            println!("sybil {attack} N={n_syb}");
        }
    }

    // S6: K Sybils donate 99% of themselves to the hub, with and without the W_e rule (§4.4).
    let mut out = fs::File::create(dir.join("donacion.csv")).unwrap();
    writeln!(out, "donors,endorsed_only,donors_rep_share,hub_rep_x").unwrap();
    for &k in &sc.donors {
        let mut s = base.clone();
        let mut group = Vec::new();
        for _ in 0..k {
            let y = s.create_account();
            s.donate(y, hub, y, U / 100 * 99).unwrap();
            group.push(y);
        }
        s.check_invariants().unwrap();
        for endorsed in [true, false] {
            let r: Vec<f64> = reputation_with(&s, Teleport::Activated, endorsed).iter().map(|&x| x as f64).collect();
            let rb = reputation_with(&base, Teleport::Activated, endorsed);
            writeln!(out, "{k},{endorsed},{:.6},{:.4}", share(&r, &group), r[hub as usize] / rb[hub as usize] as f64).unwrap();
        }
        println!("donation K={k}");
    }

    // S7: cost and determinism.
    let mut out = fs::File::create(dir.join("costo.csv")).unwrap();
    writeln!(out, "n,nnz,ms_reputation,deterministic").unwrap();
    for &n in &sc.cost_n {
        let s = honest(&sc, n, 2);
        let t = Instant::now();
        let a = reputation_with(&s, Teleport::Activated, true);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let b = reputation_with(&s, Teleport::Activated, true);
        writeln!(out, "{n},{},{ms:.1},{}", s.nnz(), a == b).unwrap();
        println!("cost n={n} {ms:.1} ms");
    }
}

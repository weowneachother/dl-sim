//! Commerce scenario (Q19, Q20): high-traffic businesses (supermarkets, petrol stations) plus people who trade with
//! each other. `x` reflects the value of the deal: each party gives `value / own_annual_income` of its portfolio.
//!
//! Usage: `comercio scenarios/comercio.toml` → `runs/<name>/<mode>_xmin<X>_dust<θ>_res<R>_<basis>.csv`, one row per sample.

use std::{fs, io::Write, path::PathBuf, time::Instant};

use dl_core::{cascade, OwnersIndex, Params, State, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
struct Scenario {
    name: String,
    seed: u64,
    days: usize,
    sample_every: usize,
    people: usize,
    /// Annual income of people: Pareto(minimum, α).
    income_min: f64,
    income_alpha: f64,
    hubs: Vec<Hub>,
    /// Deals between people (neighbours in a ring) per person and day.
    p2p_per_person_day: f64,
    p2p_ticket: f64,
    p2p_local_k: usize,
    /// "income": x = value / own gross income. "portfolio": x = value / annual value of the portfolio (final income
    /// after the cascade), recomputed every `revalue_every` days.
    #[serde(default)]
    x_basis: Vec<String>,
    #[serde(default = "thirty")]
    revalue_every: usize,
    /// Fraction of gross income that each person declares as profit and distributes (§8b.1).
    #[serde(default = "one")]
    people_margin: f64,
    sweep: Sweep,
}

#[derive(Deserialize, Clone)]
struct Hub {
    kind: String,
    count: usize,
    sales_per_day: usize,
    ticket: f64,
    /// Fraction of the population that is a customer of each shop.
    reach: f64,
    /// Margin: fraction of sales that the shop declares as profit and distributes (§8b.1).
    #[serde(default = "one")]
    margin: f64,
}

#[derive(Deserialize, Clone)]
struct Sweep {
    per_relation: Vec<bool>,
    x_min: Vec<f64>,
    dust_min: Vec<i64>,
    /// Self-ownership reserve (§3.4) that each account sets at creation, as a fraction.
    #[serde(default = "no_reserve")]
    reserve: Vec<f64>,
}

fn one() -> f64 {
    1.0
}

fn thirty() -> usize {
    30
}

fn no_reserve() -> Vec<f64> {
    vec![0.0]
}

const HELP: &str = r#"comercio — commerce scenario: high-traffic businesses and people trading

Usage: comercio <scenario.toml>

Arguments:
  <scenario.toml>  Path to the TOML scenario file.

Writes:
  runs/<name>/<mode>_xmin<X>_dust<theta>_res<R>_<basis>.csv

Options:
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    let path = dl_sim::scenario_path(HELP);
    let sc: Scenario = dl_sim::load_scenario(&path);
    let out_dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&out_dir).unwrap();
    let mut jobs = Vec::new();
    for &rel in &sc.sweep.per_relation {
        for &x in &sc.sweep.x_min {
            for &d in &sc.sweep.dust_min {
                for &r in &sc.sweep.reserve {
                    let bases = if sc.x_basis.is_empty() { vec!["income".to_string()] } else { sc.x_basis.clone() };
                    for b in bases {
                        jobs.push((rel, x, d, r, b));
                    }
                }
            }
        }
    }
    std::thread::scope(|scope| {
        for (rel, x_min, dust, reserve, basis) in jobs.iter().cloned() {
            let (sc, out_dir) = (&sc, &out_dir);
            scope.spawn(move || {
                let mode = if rel { "rel" } else { "tx" };
                let file = out_dir.join(format!("{mode}_xmin{x_min}_dust{dust}_res{reserve}_{basis}.csv"));
                let t = Instant::now();
                run(sc, rel, x_min, dust, reserve, &basis, &file);
                eprintln!("{} done in {:.1}s", file.display(), t.elapsed().as_secs_f64());
            });
        }
    });
}

fn to_x(f: f64) -> i64 {
    ((f * X_SCALE as f64).round() as i64).clamp(0, X_SCALE)
}

struct HubAcc {
    id: u32,
    kind: usize,
    customers: Vec<u32>,
}

fn run(sc: &Scenario, per_relation: bool, x_min: f64, dust_min: i64, reserve: f64, basis: &str, file: &PathBuf) {
    // "zero": nobody negotiates x, only the minimum per relationship acts.
    let (by_portfolio, zero_x) = (basis == "portfolio", basis == "zero");
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed);
    let mut state = State::new(Params { x_min: to_x(x_min), dust_min, min_per_relation: per_relation, reserve_max: U / 2 });
    // Account 0 = genesis; people 1..=people; then the shops.
    let mut income = vec![0.0f64];
    let mut margin = vec![0.0f64];
    let reserve = to_x(reserve);
    for _ in 0..sc.people {
        state.create_account_with_reserve(reserve).expect("reserve below the cap");
        let u: f64 = rng.random_range(f64::EPSILON..1.0);
        income.push(sc.income_min * u.powf(-1.0 / sc.income_alpha));
        margin.push(sc.people_margin);
    }
    let mut hubs = Vec::new();
    for (kind, h) in sc.hubs.iter().enumerate() {
        for _ in 0..h.count {
            let id = state.create_account_with_reserve(reserve).expect("reserve below the cap");
            income.push(h.sales_per_day as f64 * 365.0 * h.ticket);
            margin.push(h.margin);
            let n_cust = ((sc.people as f64) * h.reach) as usize;
            let customers = (0..n_cust).map(|_| rng.random_range(1..=sc.people as u32)).collect();
            hubs.push(HubAcc { id, kind, customers });
        }
    }
    let n_people = sc.people as u32;
    let ticket = |rng: &mut ChaCha8Rng, mean: f64| -> f64 {
        // Lognormal with σ = 0.8 and mean `mean`.
        let z: f64 = (0..12).map(|_| rng.random::<f64>()).sum::<f64>() - 6.0;
        mean * (0.8 * z - 0.32).exp()
    };

    let mut out = fs::File::create(file).unwrap();
    let mut header = String::from("day,exchanges,nnz,entries_mean,person_self_p10,person_self_p50,person_entries_p99");
    for h in &sc.hubs {
        header += &format!(",{k}_self,{k}_owners,{k}_entries,{k}_customers_held", k = h.kind);
    }
    header += ",ns_per_exchange,touched_mean";
    writeln!(out, "{header}").unwrap();

    let mut c = Counters::default();
    let p2p_per_day = (sc.people as f64 * sc.p2p_per_person_day).round() as usize;

    // Basis for setting x: at the start everyone is worth their gross income.
    let mut value = income.clone();
    for day in 1..=sc.days {
        if by_portfolio && day > 1 && (day - 1) % sc.revalue_every == 0 {
            value = final_income(&state, &income, &margin).iter().map(|&c| (c as f64 / 100.0).max(1.0)).collect();
        }
        // The day's sales interleaved with deals between people.
        let mut events: Vec<(usize, usize)> = Vec::new(); // (hub index, sale) or (usize::MAX, p2p)
        for (hi, h) in hubs.iter().enumerate() {
            events.extend((0..sc.hubs[h.kind].sales_per_day).map(|s| (hi, s)));
        }
        events.extend((0..p2p_per_day).map(|s| (usize::MAX, s)));
        for i in (1..events.len()).rev() {
            events.swap(i, rng.random_range(0..=i));
        }
        for (hi, _) in events {
            if hi == usize::MAX {
                let a = rng.random_range(1..=n_people);
                let off = rng.random_range(1..=sc.p2p_local_k as u32);
                let b = (a - 1 + off) % n_people + 1;
                let v = ticket(&mut rng, sc.p2p_ticket);
                let (xa, xb) = if zero_x { (0, 0) } else { (to_x(v / value[a as usize]), to_x(v / value[b as usize])) };
                c.exchange(&mut state, a, b, xa, xb);
            } else {
                let h = &hubs[hi];
                let cust = h.customers[rng.random_range(0..h.customers.len())];
                let v = ticket(&mut rng, sc.hubs[h.kind].ticket);
                // The shop gives v / its income; the customer, v / theirs.
                let (xa, xb) = if zero_x { (0, 0) } else { (to_x(v / value[h.id as usize]), to_x(v / value[cust as usize])) };
                c.exchange(&mut state, h.id, cust, xa, xb);
            }
        }
        if day % sc.sample_every == 0 || day == sc.days {
            let row = metrics(&state, sc, &hubs, day, &c);
            writeln!(out, "{row}").unwrap();
            c = Counters { exchanges: c.exchanges, ..Default::default() };
        }
    }
    state.check_invariants().expect("invariants at the end of the run");
    distribution(&state, sc, &hubs, &income, &margin, &file.with_extension("dist.csv"));
}

/// Phase 4 (S4): gross vs. final annual income after the cascade of §8b.2 over the `W` of the last day.
fn distribution(s: &State, sc: &Scenario, hubs: &[HubAcc], income: &[f64], margin: &[f64], file: &PathBuf) {
    let fin = final_income(s, income, margin);
    let gross: Vec<f64> = income.iter().skip(1).copied().collect();
    let final_: Vec<f64> = fin.iter().skip(1).map(|&c| c as f64 / 100.0).collect();
    let people = 1..=sc.people;
    let gross_p: Vec<f64> = income[people.clone()].to_vec();
    let final_p: Vec<f64> = fin[people].iter().map(|&c| c as f64 / 100.0).collect();
    let mut out = fs::File::create(file).unwrap();
    let mut header = String::from("gini_gross,gini_final,gini_people_gross,gini_people_final,top1_gross,top1_final,people_p50_gross,people_p50_final");
    let mut row = format!(
        "{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.0},{:.0}",
        gini(&gross), gini(&final_), gini(&gross_p), gini(&final_p), top_share(&gross, 0.01), top_share(&final_, 0.01),
        median(&gross_p), median(&final_p)
    );
    for (k, h) in sc.hubs.iter().enumerate() {
        // Fraction of the shop's gross income that it keeps: self-ownership + what reaches it from its customers.
        let hs: Vec<&HubAcc> = hubs.iter().filter(|x| x.kind == k).collect();
        let kept: f64 = hs.iter().map(|x| fin[x.id as usize] as f64 / 100.0 / income[x.id as usize]).sum::<f64>() / hs.len() as f64;
        header += &format!(",{}_final_over_gross", h.kind);
        row += &format!(",{kept:.4}");
    }
    writeln!(out, "{header}\n{row}").unwrap();
}

/// Final annual income of each account (cents) after the cascade of all gross incomes. Only declared profit (`income
/// × margin`) enters the cascade; the rest stays in the account.
fn final_income(s: &State, income: &[f64], margin: &[f64]) -> Vec<u64> {
    let idx = OwnersIndex::build(s);
    let mut fin = vec![0u64; s.len()];
    // Dust of 1 cent; genesis has no income.
    for (a, &inc) in income.iter().enumerate().skip(1) {
        let gross = (inc * 100.0).round() as u64;
        let profit = (inc * margin[a] * 100.0).round() as u64;
        fin[a] += gross - profit;
        let res = cascade(&idx, a as u32, profit, 1, 64);
        for (&i, &v) in &res.kept {
            fin[i as usize] += v;
        }
        // What is owed and what is still in cycles is credited to the source to conserve the total.
        fin[a] += res.dust_owed + res.in_flight;
    }
    fin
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

fn median(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    x[x.len() / 2]
}

#[derive(Default)]
struct Counters {
    exchanges: u64,
    win_ns: u128,
    win_touched: u64,
    win_ex: u64,
}

impl Counters {
    fn exchange(&mut self, state: &mut State, a: u32, b: u32, xa: i64, xb: i64) {
        let t = Instant::now();
        let touched = state.exchange(a, b, xa, xb).expect("valid exchange");
        self.win_ns += t.elapsed().as_nanos();
        self.win_touched += touched as u64;
        self.win_ex += 1;
        self.exchanges += 1;
    }
}

fn metrics(s: &State, sc: &Scenario, hubs: &[HubAcc], day: usize, c: &Counters) -> String {
    let (exchanges, ns, touched, ex) = (c.exchanges, c.win_ns, c.win_touched, c.win_ex);
    let n = s.len();
    let nnz = s.nnz();
    let mut owners = vec![0usize; n];
    for a in &s.accounts {
        for &j in a.holdings.keys() {
            owners[j as usize] += 1;
        }
    }
    let self_of = |i: usize| s.accounts[i].holdings.get(&(i as u32)).map_or(0, |h| h.w) as f64 / U as f64;
    let mut pself: Vec<f64> = (1..=sc.people).map(self_of).collect();
    pself.sort_unstable_by(f64::total_cmp);
    let mut pent: Vec<usize> = (1..=sc.people).map(|i| s.accounts[i].holdings.len()).collect();
    pent.sort_unstable();
    let pct = |v: &[f64], p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    let mut row = format!(
        "{day},{exchanges},{nnz},{:.2},{:.6},{:.6},{}",
        nnz as f64 / n as f64,
        pct(&pself, 0.1),
        pct(&pself, 0.5),
        pent[((pent.len() - 1) as f64 * 0.99) as usize]
    );
    for k in 0..sc.hubs.len() {
        let hs: Vec<&HubAcc> = hubs.iter().filter(|h| h.kind == k).collect();
        let m = hs.len() as f64;
        let avg = |f: &dyn Fn(&HubAcc) -> f64| hs.iter().map(|h| f(h)).sum::<f64>() / m;
        row += &format!(
            ",{:.6},{:.1},{:.1},{:.1}",
            avg(&|h| self_of(h.id as usize)),
            avg(&|h| owners[h.id as usize] as f64),
            avg(&|h| s.accounts[h.id as usize].holdings.len() as f64),
            avg(&|h| s.accounts[h.id as usize].holdings.keys().filter(|&&j| j >= 1 && j <= sc.people as u32).count() as f64),
        );
    }
    row += &format!(
        ",{:.0},{:.1}",
        if ex > 0 { ns as f64 / ex as f64 } else { 0.0 },
        if ex > 0 { touched as f64 / ex as f64 } else { 0.0 }
    );
    row
}

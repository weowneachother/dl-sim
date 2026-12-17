//! Full economy (SIM_ECONOMIA.md): households, firms by sector, government and external sector, calibrated with real
//! data (E1–E4). Each payment is an `EXCHANGE`; declared profit is distributed in a cascade (§8b.2) and compared
//! against the same economy without DL (all the profit goes to the owner).
//!
//! Usage: `economia scenarios/tuvalu.toml [--trace]` → `runs/<name>/xmin<X>_xag<Y>.json` (series of indicators) and
//! `.csv`. With `--trace` it also writes `<file>.trace.json`: a compact trace for the viewer `viewer/index.html` with
//! flows aggregated by class (households by decile, firms by sector, government, external sector), aggregate
//! ownership, a sample of events, named accounts that are followed, and snapshots of the aggregate `W` graph (see
//! `Tracer`).

use std::{collections::HashMap, fmt::Write as _, fs, path::PathBuf, time::Instant};

use dl_core::{reputation, AccountId, Params, State, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scenario {
    name: String,
    seed: u64,
    days: usize,
    sample_every: usize,
    pop: Pop,
    ext: External,
    gov: Gov,
    hh: Households,
    kinds: Vec<Kind>,
    dl: Dl,
    #[serde(default)]
    attack: Attack,
    /// Endogenous adoption (Granovetter on the network of purchases and employment). Without this section, everyone
    /// uses DL from day 1.
    adopt: Option<Adopt>,
    sweep: Sweep,
}

#[derive(Deserialize, Clone)]
struct Adopt {
    /// Initial fraction of adults and of firms that use DL.
    p0: f64,
    #[serde(default)]
    biz0: f64,
    /// The government uses DL from the start (pays wages and buys through DL).
    #[serde(default)]
    gov: bool,
    /// If it does not start out adopted, the government adopts when this fraction of adults already uses DL.
    #[serde(default = "half")]
    gov_theta: f64,
    /// A buyer with DL chooses a firm with DL `pref` times more than one without DL.
    #[serde(default = "one")]
    pref: f64,
    /// Threshold of each account ~ U(theta_min, theta_max): it adopts when that fraction of its network (purchases,
    /// sales or employees) uses DL.
    #[serde(default = "half")]
    theta_max: f64,
    /// Floor of the threshold: the threshold is U(theta_min, theta_max). With floor 0 there is always someone who
    /// adopts with almost nothing.
    #[serde(default)]
    theta_min: f64,
    /// Shift of the threshold by income rank: the richest adult adds `rich_resist/2`, the poorest subtracts it.
    #[serde(default)]
    rich_resist: f64,
    /// If the employer uses DL, the wage arrives at the employee's distribution address: they adopt without deciding.
    #[serde(default = "yes")]
    payroll_norm: bool,
    /// How often, in days, decisions are reviewed.
    #[serde(default = "thirty")]
    every: usize,
    /// Spontaneous adoption (Bass innovation): annual probability that an account without DL adopts on its own.
    #[serde(default)]
    spont: f64,
    /// Bass imitation: the annual probability of adopting spontaneously rises by `imitate × fraction of adults with
    /// DL`.
    #[serde(default)]
    imitate: f64,
    /// Bass potential market: only this fraction of accounts adopts by innovation or imitation; the rest, only
    /// through their network.
    #[serde(default = "one")]
    market: f64,
    /// Exit with hysteresis: whoever uses DL leaves it if the fraction of their network with DL falls below `exit *
    /// threshold`. 0 = never leaves.
    #[serde(default)]
    exit: f64,
    /// Policy event (El Salvador 2021 type): on that day the government adopts and a push of adults and firms enters.
    #[serde(default)]
    shock_day: Option<usize>,
    #[serde(default)]
    shock_adults: f64,
    #[serde(default)]
    shock_biz: f64,
}

#[derive(Deserialize)]
struct Pop {
    households: usize,
    household_size_mean: f64,
    /// Scales everything (households, jobs, firms and aggregate amounts) for small tests with the same structure.
    #[serde(default = "one")]
    scale: f64,
    /// Fraction of each household aged 15 or over: each adult is an account.
    adults_share: f64,
}

/// Income entering from outside, in AUD per year. The government's items are used for calibration, not for the
/// distribution.
#[allow(dead_code)]
#[derive(Deserialize)]
struct External {
    fishing: f64,
    dottv: f64,
    trust_fund: f64,
    grants: f64,
    remittances: f64,
    remittance_household_share: f64,
}

#[derive(Deserialize)]
struct Gov {
    employees: usize,
    wage_mean: f64,
    #[serde(default = "sigma_wage")]
    wage_sigma: f64,
    /// Transfers to households (pensions, scholarships), AUD/year, distributed per household.
    transfers: f64,
    /// Government purchases from local firms, AUD/year, according to `Kind::gov_share`.
    purchases: f64,
}

#[derive(Deserialize)]
struct Households {
    /// Fraction of monetary income that is spent at local firms.
    consume_rate: f64,
    purchases_per_adult_day: f64,
    /// Own production (fishing, pulaka), AUD per person per year. It does not go through DL; it counts equally in
    /// both incomes.
    subsistence_per_capita: f64,
    /// Imputed rent of owner-occupied housing, AUD per person per year (HIES: ~14% of income). Equal in both incomes.
    #[serde(default)]
    imputed_rent_per_capita: f64,
    /// The owners of private firms come from the richest `owner_pool` of adults.
    owner_pool: f64,
    /// Fraction of the wage that each person routes into their distribution address (§8b.1): it is distributed by
    /// `W[·][a]` just like the profit of a firm. 0 = only firms distribute.
    #[serde(default)]
    wage_dist: f64,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Kind {
    kind: String,
    count: usize,
    #[serde(default)]
    public: bool,
    employees: usize,
    wage_mean: f64,
    /// Share of household spending.
    spend_share: f64,
    #[serde(default)]
    gov_share: f64,
    /// Declared profit over sales (§8b.1).
    margin: f64,
    /// Fraction of sales that is paid to suppliers abroad.
    import_share: f64,
    #[serde(default = "one")]
    popularity_sigma: f64,
    #[serde(default = "sigma_wage")]
    wage_sigma: f64,
}

#[derive(Deserialize)]
struct Dl {
    dust_min: i64,
    /// Margin that external suppliers declare on what they sell in the country.
    ext_margin: f64,
    #[serde(default = "max_hops")]
    max_hops: usize,
    /// Self-ownership reserve (fraction of U) with which local and external accounts are created (§3.4; Q27 approved:
    /// 0.5 by default in the wallet, the same for people and businesses). 0 = no reserve.
    #[serde(default)]
    reserve: f64,
    /// Normal return r of Q27 (§8b.1): declared profit = profit − r·K; r·K stays entirely with the owner. 0 = the
    /// accounting profit is declared.
    #[serde(default)]
    rk: f64,
    /// K / annual sales of each firm, for r·K. [EST] economia.rs does not model capital.
    #[serde(default = "capital_sales")]
    capital_sales: f64,
    /// What the cascade leaves in a firm's account (its self-ownership, ≥ the reserve) belongs to the owner, or to
    /// the government if the company is public. Without this it is lost (before, ~3.5% of what was declared; with a
    /// 50% reserve it is ≥ half).
    #[serde(default)]
    self_to_owner: bool,
}

#[derive(Deserialize, Default)]
struct Attack {
    #[serde(default)]
    sybils: usize,
    #[serde(default)]
    sybil_day: usize,
    /// Fraction of private firms that evade `evade` of their profit.
    #[serde(default)]
    evaders: f64,
    #[serde(default)]
    evade: f64,
    /// Probability that an evaded sale is reported (§8c.3).
    #[serde(default)]
    report: f64,
    #[serde(default = "ten")]
    fine_m: f64,
}

#[derive(Deserialize)]
struct Sweep {
    x_min: Vec<f64>,
    x_ag: Vec<f64>,
    /// Extra seeds (paired: the same seed gives the same economy in each variant). Empty = only `seed`.
    #[serde(default)]
    seeds: Vec<u64>,
}

fn one() -> f64 {
    1.0
}
fn half() -> f64 {
    0.5
}
fn yes() -> bool {
    true
}
fn thirty() -> usize {
    30
}
fn ten() -> f64 {
    10.0
}
fn sigma_wage() -> f64 {
    0.4
}
fn max_hops() -> usize {
    200
}
fn capital_sales() -> f64 {
    0.6
}

fn to_x(f: f64) -> i64 {
    ((f * X_SCALE as f64).round() as i64).clamp(0, X_SCALE)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.iter().find(|a| !a.starts_with("--")).expect("usage: economia <scenario.toml> [--trace]").clone();
    let trace = args.iter().any(|a| a == "--trace");
    let mut sc: Scenario = toml::from_str(&fs::read_to_string(&path).expect("read scenario")).expect("valid TOML");
    let k = sc.pop.scale;
    if k != 1.0 {
        let n = |x: usize| ((x as f64 * k).round() as usize).max(1);
        sc.pop.households = n(sc.pop.households);
        sc.gov.employees = n(sc.gov.employees);
        for m in [&mut sc.ext.fishing, &mut sc.ext.dottv, &mut sc.ext.trust_fund, &mut sc.ext.grants, &mut sc.ext.remittances, &mut sc.gov.transfers, &mut sc.gov.purchases] {
            *m *= k;
        }
        for kd in &mut sc.kinds {
            kd.count = n(kd.count);
            kd.employees = n(kd.employees);
        }
    }
    let out_dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&out_dir).unwrap();
    let seeds = if sc.sweep.seeds.is_empty() { vec![sc.seed] } else { sc.sweep.seeds.clone() };
    let multi = seeds.len() > 1;
    let mut jobs: Vec<(f64, f64, u64)> = Vec::new();
    for &a in &sc.sweep.x_min {
        for &b in &sc.sweep.x_ag {
            jobs.extend(seeds.iter().map(|&z| (a, b, z)));
        }
    }
    // One run per available thread at a time.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let queue = std::sync::Mutex::new(jobs);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let (sc, out_dir, queue) = (&sc, &out_dir, &queue);
            scope.spawn(move || loop {
                let Some((x_min, x_ag, seed)) = queue.lock().unwrap().pop() else { break };
                let t = Instant::now();
                let tag = if multi { format!("_s{seed}") } else { String::new() };
                let file = out_dir.join(format!("xmin{x_min}_xag{x_ag}{tag}"));
                run(sc, x_min, x_ag, seed, &file, trace);
                eprintln!("{} done in {:.1}s", file.display(), t.elapsed().as_secs_f64());
            });
        }
    });
}

// ---------- Agents ----------

struct Adult {
    id: AccountId,
    hh: usize,
    /// AUD per year.
    wage: f64,
    employer: Option<AccountId>,
}

struct Biz {
    id: AccountId,
    kind: usize,
    owner: Option<usize>, // adult index; None = public company (owner: government)
    evade: f64,
}

fn lognormal(rng: &mut ChaCha8Rng, mean: f64, sigma: f64) -> f64 {
    let (u1, u2): (f64, f64) = (rng.random_range(f64::EPSILON..1.0), rng.random());
    let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    mean * (sigma * z - sigma * sigma / 2.0).exp()
}

fn poisson(rng: &mut ChaCha8Rng, l: f64) -> usize {
    let (mut k, mut p, u) = (0, (-l).exp(), rng.random::<f64>());
    let mut s = p;
    while u > s && k < 50 {
        k += 1;
        p *= l / k as f64;
        s += p;
    }
    k
}

/// Chooses a firm in the sector by popularity; a buyer with DL rejects one without DL with prob. 1 − 1/pref.
fn choose(rng: &mut ChaCha8Rng, ids: &[usize], cum: &[f64], biz: &[Biz], on: &[bool], buyer_on: bool, ad: &Option<Adopt>) -> usize {
    let pref = ad.as_ref().map_or(1.0, |a| a.pref);
    loop {
        let b = ids[pick(cum, rng.random())];
        if !buyer_on || pref <= 1.0 || on[biz[b].id as usize] || rng.random::<f64>() < 1.0 / pref {
            return b;
        }
    }
}

fn pick(cum: &[f64], u: f64) -> usize {
    let t = u * cum[cum.len() - 1];
    cum.partition_point(|&c| c < t).min(cum.len() - 1)
}

fn run(sc: &Scenario, x_min: f64, x_ag: f64, seed: u64, file: &PathBuf, trace: bool) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut s = State::new(Params { x_min: to_x(x_min), dust_min: sc.dl.dust_min, min_per_relation: true, reserve_max: U / 2 });
    let x_ag = to_x(x_ag);
    let ex = |s: &mut State, a: AccountId, b: AccountId, x: i64| {
        s.exchange(a, b, x, x).expect("valid exchange");
    };

    // Accounts: 0 genesis, 1 government, 2..=6 external income sources, then one external supplier per sector. All
    // except genesis and the Sybils are born with the reserve of `dl.reserve` (§3.4).
    let res_u = (sc.dl.reserve * U as f64).round() as i64;
    let mk = |s: &mut State| s.create_account_with_reserve(res_u).expect("reserve within ρ_max");
    let genesis: AccountId = 0; // created by `State::new`
    let gov = mk(&mut s);
    let fishing = mk(&mut s);
    let dottv = mk(&mut s);
    let trust = mk(&mut s);
    let donors = mk(&mut s);
    let diaspora = mk(&mut s);
    let suppliers: Vec<AccountId> = sc.kinds.iter().map(|_| mk(&mut s)).collect();
    let n_ext = 5 + suppliers.len();
    let is_ext = |i: AccountId| (fishing..fishing + n_ext as AccountId).contains(&i);

    // Households and adults.
    let mut hh_size = Vec::with_capacity(sc.pop.households);
    let mut hh_adults: Vec<Vec<usize>> = Vec::new();
    let mut adults: Vec<Adult> = Vec::new();
    for h in 0..sc.pop.households {
        let size = (1 + poisson(&mut rng, sc.pop.household_size_mean - 1.0)).max(1);
        let na = ((size as f64 * sc.pop.adults_share).round() as usize).clamp(1, size);
        hh_size.push(size as f64);
        let mut members = Vec::new();
        for _ in 0..na {
            members.push(adults.len());
            adults.push(Adult { id: mk(&mut s), hh: h, wage: 0.0, employer: None });
        }
        hh_adults.push(members);
    }

    // Firms, with lognormal popularity within each sector.
    let mut biz: Vec<Biz> = Vec::new();
    let mut by_kind: Vec<Vec<usize>> = vec![Vec::new(); sc.kinds.len()];
    let mut pop_cum: Vec<Vec<f64>> = vec![Vec::new(); sc.kinds.len()];
    for (k, kd) in sc.kinds.iter().enumerate() {
        let mut acc = 0.0;
        for _ in 0..kd.count {
            by_kind[k].push(biz.len());
            biz.push(Biz { id: mk(&mut s), kind: k, owner: None, evade: 0.0 });
            acc += lognormal(&mut rng, 1.0, kd.popularity_sigma);
            pop_cum[k].push(acc);
        }
    }

    // Employment: government and then each sector, among adults without a job.
    let mut free: Vec<usize> = (0..adults.len()).collect();
    for i in (1..free.len()).rev() {
        free.swap(i, rng.random_range(0..=i));
    }
    for _ in 0..sc.gov.employees.min(free.len()) {
        let a = free.pop().unwrap();
        adults[a].wage = lognormal(&mut rng, sc.gov.wage_mean, sc.gov.wage_sigma);
        adults[a].employer = Some(gov);
    }
    for (k, kd) in sc.kinds.iter().enumerate() {
        if by_kind[k].is_empty() {
            continue;
        }
        for _ in 0..kd.employees.min(free.len()) {
            let a = free.pop().unwrap();
            let b = by_kind[k][pick(&pop_cum[k], rng.random())];
            adults[a].wage = lognormal(&mut rng, kd.wage_mean, kd.wage_sigma);
            adults[a].employer = Some(biz[b].id);
        }
    }

    // Non-wage income per household (AUD/year): remittances, transfers and subsistence.
    let n_hh = sc.pop.households;
    let mut remit = vec![0.0; n_hh];
    let receivers: Vec<usize> = (0..n_hh).filter(|_| rng.random::<f64>() < sc.ext.remittance_household_share).collect();
    let weights: Vec<f64> = receivers.iter().map(|_| lognormal(&mut rng, 1.0, 0.8)).collect();
    let wsum: f64 = weights.iter().sum::<f64>().max(1e-9);
    for (&h, w) in receivers.iter().zip(&weights) {
        remit[h] = sc.ext.remittances * w / wsum;
    }
    let transfer = sc.gov.transfers / n_hh as f64;
    let subsist: Vec<f64> = hh_size.iter().map(|&z| z * (sc.hh.subsistence_per_capita + sc.hh.imputed_rent_per_capita)).collect();

    // Owners of private firms: from the `owner_pool` of adults with the most wage + remittance.
    let mut rich: Vec<usize> = (0..adults.len()).collect();
    rich.sort_by(|&a, &b| {
        let v = |i: usize| adults[i].wage + remit[adults[i].hh] / hh_adults[adults[i].hh].len() as f64;
        v(b).total_cmp(&v(a))
    });
    rich.truncate(((adults.len() as f64 * sc.hh.owner_pool) as usize).max(1));
    for b in biz.iter_mut() {
        if !sc.kinds[b.kind].public {
            b.owner = Some(rich[rng.random_range(0..rich.len())]);
            if rng.random::<f64>() < sc.attack.evaders {
                b.evade = sc.attack.evade;
            }
        }
    }

    // Bootstrap (§3.3): genesis exchanges with the government, some firms and some adults.
    ex(&mut s, genesis, gov, 0);
    for k in 0..by_kind.len() {
        if let Some(&b) = by_kind[k].first() {
            ex(&mut s, genesis, biz[b].id, 0);
        }
    }
    for k in 0..5.min(adults.len()) {
        ex(&mut s, genesis, adults[k * 97 % adults.len()].id, 0);
    }

    // Adoption: who uses DL. Genesis, external accounts and Sybils always; the rest according to `[adopt]`.
    let adopt = sc.adopt.clone();
    let mut on = vec![adopt.is_none(); s.len()];
    for i in 0..=(fishing as usize + n_ext - 1) {
        on[i] = true;
    }
    let mut theta_a = vec![0.0f64; adults.len()];
    let mut theta_b = vec![0.0f64; biz.len()];
    let mut eligible = vec![false; s.len()];
    if let Some(ad) = &adopt {
        on[gov as usize] = ad.gov;
        let mut rank: Vec<usize> = (0..adults.len()).collect();
        rank.sort_by(|&x, &y| (adults[x].wage + remit[adults[x].hh]).total_cmp(&(adults[y].wage + remit[adults[y].hh])));
        let n = adults.len().max(2) as f64 - 1.0;
        for (r, &i) in rank.iter().enumerate() {
            theta_a[i] = (ad.theta_min + rng.random::<f64>() * (ad.theta_max - ad.theta_min) + ad.rich_resist * (r as f64 / n - 0.5)).clamp(0.0, 1.0);
        }
        for t in theta_b.iter_mut() {
            *t = ad.theta_min + rng.random::<f64>() * (ad.theta_max - ad.theta_min);
        }
        for a in &adults {
            on[a.id as usize] = rng.random::<f64>() < ad.p0;
            eligible[a.id as usize] = rng.random::<f64>() < ad.market;
        }
        for b in &biz {
            on[b.id as usize] = rng.random::<f64>() < ad.biz0;
            eligible[b.id as usize] = rng.random::<f64>() < ad.market;
        }
    }
    let mut spend_dl = vec![0.0f64; adults.len()];
    let mut spend_all = vec![0.0f64; adults.len()];
    let mut sales_dl = vec![0.0f64; biz.len()];
    let mut sales_all = vec![0.0f64; biz.len()];
    let mut wage_out = vec![0.0f64; adults.len()]; // wage that entered the distribution address in the window
    let (mut vol_dl, mut vol_all) = (0.0f64, 0.0f64);

    // Daily purchase budget of each adult: the household's local spending split among its adults.
    let budget: Vec<f64> = adults
        .iter()
        .map(|a| {
            let h = a.hh;
            let money: f64 = hh_adults[h].iter().map(|&i| adults[i].wage).sum::<f64>() + remit[h] + transfer;
            money * sc.hh.consume_rate / hh_adults[h].len() as f64 / 365.0
        })
        .collect();
    let spend_cum: Vec<f64> = sc
        .kinds
        .iter()
        .enumerate()
        .scan(0.0, |acc, (k, kd)| {
            *acc += if by_kind[k].is_empty() { 0.0 } else { kd.spend_share };
            Some(*acc)
        })
        .collect();

    // Accumulators of the sampling window.
    let n0 = s.len();
    let mut profit = vec![0.0f64; n0]; // declared profit per account (enters the cascade)
    let mut profit_ema = vec![0.0f64; n0]; // AUD/year, to value units in the fine
    let mut base_extra = vec![0.0f64; adults.len()]; // profit that without DL goes to the owner
    let mut dl_extra = vec![0.0f64; adults.len()]; // evaded profit: goes straight to the owner with DL too
    let mut biz_profit = vec![0.0f64; biz.len()]; // profit in the window per private firm (counterfactual of sharing with employees)
    // Employees of each firm, for profit sharing with workers.
    let mut staff: Vec<Vec<usize>> = vec![Vec::new(); biz.len()];
    {
        let ix: std::collections::HashMap<AccountId, usize> = biz.iter().enumerate().map(|(i, b)| (b.id, i)).collect();
        for (ai, a) in adults.iter().enumerate() {
            if let Some(&bi) = a.employer.and_then(|e| ix.get(&e)) {
                staff[bi].push(ai);
            }
        }
    }
    let mut tr: Option<Tracer> = trace.then(|| {
        Tracer::new(TraceSetup {
            sc,
            x_min,
            x_ag: x_ag as f64 / X_SCALE as f64,
            seed,
            gov,
            ext0: fishing,
            n_ext,
            adults: &adults,
            biz: &biz,
            hh_adults: &hh_adults,
            hh_size: &hh_size,
            remit: &remit,
            transfer,
            subsist: &subsist,
            pop_cum: &pop_cum,
            by_kind: &by_kind,
            staff: &staff,
            n_acc: s.len(),
        })
    });
    let (mut soe_base, mut soe_direct) = (0.0f64, 0.0f64); // profit of public companies: without DL / straight to the government with DL
    let (mut fines, mut gain) = (0.0f64, 0.0f64);
    let mut sybils: Vec<AccountId> = Vec::new();
    let mut attacker: Option<usize> = None;
    let mut series = String::new();
    let mut csv = String::from("day,cons,gini,med,part,self,top,gen,syb,eva,gini_base,gini_dl,med_base,med_dl,leak,gov_kept,nnz,entries_mean,secs,gini_div,gini_tax,gini_share,gini_coop,moved\n");
    let t0 = Instant::now();
    let mut window_start = 1usize;
    let (mut t_buy, mut t_biz) = (0.0f64, 0.0f64);

    for day in 1..=sc.days {
        // Monthly payments: wages, external income of the government, remittances and transfers.
        if day % 30 == 1 {
            for a in &adults {
                if let Some(e) = a.employer {
                    if on[e as usize] && on[a.id as usize] {
                        ex(&mut s, e, a.id, 0);
                    }
                }
            }
            if on[gov as usize] {
                for e in [fishing, dottv, trust, donors] {
                    ex(&mut s, e, gov, 0);
                }
            }
            for (h, members) in hh_adults.iter().enumerate() {
                let head = adults[members[0]].id;
                if remit[h] > 0.0 && on[head as usize] {
                    ex(&mut s, diaspora, head, 0);
                }
                if transfer > 0.0 && on[head as usize] && on[gov as usize] {
                    ex(&mut s, gov, head, 0);
                }
            }
        }
        // Sybil attack (§3.3): one adult creates accounts that only endorse each other.
        if sc.attack.sybils > 0 && day == sc.attack.sybil_day.max(1) {
            let a = rng.random_range(0..adults.len());
            attacker = Some(a);
            for _ in 0..sc.attack.sybils {
                let y = s.create_account();
                on.push(true);
                ex(&mut s, adults[a].id, y, 0);
                sybils.push(y);
            }
        }
        for k in 0..sybils.len() {
            let j = sybils[rng.random_range(0..sybils.len())];
            if j != sybils[k] {
                ex(&mut s, sybils[k], j, to_x(0.05));
            }
        }
        profit.resize(s.len(), 0.0);
        profit_ema.resize(s.len(), 0.0);

        let tp = Instant::now();
        // Household purchases.
        let mut sales = vec![0.0f64; biz.len()];
        let mut sales_n = vec![0u32; biz.len()];
        for (ai, a) in adults.iter().enumerate() {
            let c = poisson(&mut rng, sc.hh.purchases_per_adult_day);
            if c == 0 || budget[ai] <= 0.0 {
                continue;
            }
            let amt = budget[ai] / sc.hh.purchases_per_adult_day;
            let a_on = on[a.id as usize];
            for _ in 0..c {
                let k = pick(&spend_cum, rng.random());
                let b = choose(&mut rng, &by_kind[k], &pop_cum[k], &biz, &on, a_on, &adopt);
                sales[b] += amt;
                sales_n[b] += 1;
                let b_on = on[biz[b].id as usize];
                spend_all[ai] += amt;
                sales_all[b] += amt;
                vol_all += amt;
                if b_on {
                    spend_dl[ai] += amt;
                }
                if a_on {
                    sales_dl[b] += amt;
                }
                let new = tr.is_some() && a_on && b_on && !s.relations.contains_key(&(a.id.min(biz[b].id), a.id.max(biz[b].id)));
                if a_on && b_on {
                    vol_dl += amt;
                    ex(&mut s, a.id, biz[b].id, x_ag);
                }
                if let Some(t) = tr.as_mut() {
                    t.buy(day, a.id, biz[b].id, k, amt, a_on && b_on, new);
                }
            }
        }
        // Government purchases: three per sector and day.
        let gov_total: f64 = sc.kinds.iter().enumerate().filter(|(k, _)| !by_kind[*k].is_empty()).map(|(_, kd)| kd.gov_share).sum();
        if gov_total > 0.0 {
            for (k, kd) in sc.kinds.iter().enumerate() {
                if kd.gov_share <= 0.0 || by_kind[k].is_empty() {
                    continue;
                }
                let amt = sc.gov.purchases / 365.0 * kd.gov_share / gov_total / 3.0;
                let g_on = on[gov as usize];
                for _ in 0..3 {
                    let b = choose(&mut rng, &by_kind[k], &pop_cum[k], &biz, &on, g_on, &adopt);
                    sales[b] += amt;
                    sales_n[b] += 1;
                    sales_all[b] += amt;
                    vol_all += amt;
                    if g_on {
                        sales_dl[b] += amt;
                    }
                    let dl = g_on && on[biz[b].id as usize];
                    let new = tr.is_some() && dl && !s.relations.contains_key(&(gov.min(biz[b].id), gov.max(biz[b].id)));
                    if dl {
                        vol_dl += amt;
                        ex(&mut s, gov, biz[b].id, x_ag);
                    }
                    if let Some(t) = tr.as_mut() {
                        t.buy(day, gov, biz[b].id, k, amt, dl, new);
                    }
                }
            }
        }
        // Wages that enter each person's distribution address.
        if sc.hh.wage_dist > 0.0 {
            for (ai, a) in adults.iter().enumerate() {
                // The wage reaches the distribution address only if employee and employer use DL.
                if on[a.id as usize] && a.employer.is_some_and(|e| on[e as usize]) {
                    let w = a.wage / 365.0 * sc.hh.wage_dist;
                    profit[a.id as usize] += w;
                    wage_out[ai] += w;
                }
            }
        }
        t_buy += tp.elapsed().as_secs_f64();
        let tp = Instant::now();
        // Imports (weekly) and profit of the day.
        for (bi, b) in biz.iter().enumerate() {
            let kd = &sc.kinds[b.kind];
            if sales[bi] <= 0.0 {
                continue;
            }
            let b_on = on[b.id as usize];
            let imports = sales[bi] * kd.import_share;
            if b_on {
                profit[suppliers[b.kind] as usize] += imports * sc.dl.ext_margin;
                if day % 7 == (bi % 7) && kd.import_share > 0.0 {
                    ex(&mut s, b.id, suppliers[b.kind], x_ag);
                }
            }
            let p = sales[bi] * kd.margin;
            profit_ema[b.id as usize] += (p * 365.0 - profit_ema[b.id as usize]) / 30.0;
            // Firm without DL: all the profit goes to the owner in both scenarios.
            let evaded = if b_on { p * b.evade } else { p };
            // Normal return r·K (Q27, §8b.1): stays entirely with the owner, outside the cascade.
            let normal = if b_on { (sales[bi] * sc.dl.capital_sales * sc.dl.rk).min(p - evaded).max(0.0) } else { 0.0 };
            if b_on {
                profit[b.id as usize] += p - evaded - normal;
            }
            if let Some(o) = b.owner {
                base_extra[o] += p;
                biz_profit[bi] += p;
                dl_extra[o] += evaded + normal;
            } else {
                soe_base += p;
                soe_direct += evaded + normal;
            }
            if let Some(t) = tr.as_mut() {
                let oc = b.owner.map_or(t.g, |o| t.cls_of(adults[o].id));
                t.biz_day(bi, b.kind, sales[bi], imports, p, evaded, normal, b_on, oc);
            }
            // Reports (§8c.3–§8c.5): fine = M · evaded · fraction reported · (1 − self-ownership).
            if b_on && evaded > 0.0 {
                let selfw = s.holding(b.id, b.id).w as f64 / U as f64;
                gain += evaded * (1.0 - selfw);
                let n_ev = sales_n[bi] as f64 * b.evade;
                let reported = (0..n_ev.round() as usize).filter(|_| rng.random::<f64>() < sc.attack.report).count() as f64;
                if reported > 0.0 {
                    let fine = sc.attack.fine_m * evaded * (reported / n_ev.max(1.0)) * (1.0 - selfw);
                    let reporter = adults[rng.random_range(0..adults.len())].id;
                    let ema = &profit_ema;
                    // Price in µAUD per unit: annual profit of the account divided into U units.
                    let price = |j: AccountId| (ema.get(j as usize).copied().unwrap_or(0.0) * 1e6 / U as f64) as u128;
                    if let Ok(out) = s.collect_fine(b.id, reporter, (fine * 1e6) as u128, price) {
                        fines += out.collected as f64 / 1e6;
                        if let Some(t) = tr.as_mut() {
                            t.fine(day, b.id, reporter, out.collected as f64 / 1e6);
                        }
                    }
                }
            }
        }

        t_biz += tp.elapsed().as_secs_f64();
        // Adoption decisions: each account looks at how much of its network already uses DL; with `exit` > 0 it can
        // also leave.
        if let Some(ad) = adopt.as_ref().filter(|ad| day % ad.every == 0) {
            let staff_on = |bi: usize| {
                let st = &staff[bi];
                if st.is_empty() { 0.0 } else { st.iter().filter(|&&i| on[adults[i].id as usize]).count() as f64 / st.len() as f64 }
            };
            let frac_prev = adults.iter().filter(|a| on[a.id as usize]).count() as f64 / adults.len() as f64;
            let sp = 1.0 - (1.0 - (ad.spont + ad.imitate * frac_prev / ad.market).min(1.0)).powf(ad.every as f64 / 365.0);
            let shock = ad.shock_day.is_some_and(|d| day >= d && day < d + ad.every);
            let net_b: Vec<f64> = (0..biz.len())
                .map(|bi| {
                    let sold = if sales_all[bi] > 0.0 { sales_dl[bi] / sales_all[bi] } else { 0.0 };
                    sold.max(staff_on(bi))
                })
                .collect();
            for bi in 0..biz.len() {
                let id = biz[bi].id as usize;
                if on[id] {
                    // A firm without sales in the window does not leave for lack of data.
                    if ad.exit > 0.0 && sales_all[bi] > 0.0 && net_b[bi] < ad.exit * theta_b[bi] {
                        on[id] = false;
                    }
                } else if net_b[bi] >= theta_b[bi] || (eligible[id] && rng.random::<f64>() < sp) || (shock && rng.random::<f64>() < ad.shock_biz) {
                    on[id] = true;
                }
            }
            if shock {
                on[gov as usize] = true;
            }
            let frac_on = adults.iter().filter(|a| on[a.id as usize]).count() as f64 / adults.len() as f64;
            if !on[gov as usize] && frac_on >= ad.gov_theta {
                on[gov as usize] = true;
            }
            for (ai, a) in adults.iter().enumerate() {
                let id = a.id as usize;
                let by_payroll = ad.payroll_norm && a.employer.is_some_and(|e| on[e as usize]);
                let bought = if spend_all[ai] > 0.0 { spend_dl[ai] / spend_all[ai] } else { 0.0 };
                if on[id] {
                    if ad.exit > 0.0 && !by_payroll && spend_all[ai] > 0.0 && bought < ad.exit * theta_a[ai] {
                        on[id] = false;
                    }
                } else if by_payroll || bought >= theta_a[ai] || (eligible[id] && rng.random::<f64>() < sp) || (shock && rng.random::<f64>() < ad.shock_adults) {
                    on[id] = true;
                }
            }
            spend_dl.iter_mut().for_each(|x| *x = 0.0);
            spend_all.iter_mut().for_each(|x| *x = 0.0);
            sales_dl.iter_mut().for_each(|x| *x = 0.0);
            sales_all.iter_mut().for_each(|x| *x = 0.0);
        }
        if day % sc.sample_every == 0 || day == sc.days {
            let tp = Instant::now();
            let span = (day + 1 - window_start) as f64;
            let annual = 365.0 / span;
            // Aggregate cascade (§8b.2): linear, so distributing the sum is equivalent to distributing each income.
            let od = tr.as_ref().map(|t| cascade_od(&s, &profit, &t.src_of(s.len()), t.ns, sc.dl.max_hops));
            let kept = match (&od, &tr) {
                (Some(od), Some(t)) => od.chunks(t.ns).map(|c| c.iter().sum()).collect(),
                _ => cascade_all(&s, &profit, sc.dl.max_hops),
            };
            // Self-ownership of the firm: with `self_to_owner` it belongs to the owner (or to the government if
            // public).
            let mut own_self = vec![0.0f64; adults.len()];
            let mut gov_self = 0.0f64;
            if sc.dl.self_to_owner {
                for b in &biz {
                    match b.owner {
                        Some(o) => own_self[o] += kept[b.id as usize],
                        None => gov_self += kept[b.id as usize],
                    }
                }
            }
            let t_cas = tp.elapsed().as_secs_f64();
            let total: f64 = profit.iter().sum::<f64>().max(1e-9);
            let leak = (0..s.len()).filter(|&i| is_ext(i as AccountId)).map(|i| kept[i]).sum::<f64>() / total;
            let gov_kept = kept[gov as usize] / total;
            // Annual income per adult: wage + profit (without DL: the owner's; with DL: the cascade).
            let mut inc_b = vec![0.0f64; adults.len()];
            let mut inc_d = vec![0.0f64; adults.len()];
            for (i, a) in adults.iter().enumerate() {
                inc_b[i] = a.wage + base_extra[i] * annual;
                inc_d[i] = a.wage + (dl_extra[i] + kept[a.id as usize] + own_self[i] - wage_out[i]) * annual;
            }
            if let Some(a) = attacker {
                inc_d[a] += sybils.iter().map(|&y| kept[y as usize]).sum::<f64>() * annual;
            }
            // Per capita household income (like the HIES): adults + remittances + transfers + subsistence.
            let pc = |inc: &[f64]| -> Vec<f64> {
                (0..n_hh)
                    .map(|h| (hh_adults[h].iter().map(|&i| inc[i]).sum::<f64>() + remit[h] + transfer + subsist[h]) / hh_size[h])
                    .collect()
            };
            let (pb, pd) = (pc(&inc_b), pc(&inc_d));
            let (gb, gd, mb, md) = (gini(&pb), gini(&pd), median(&pb), median(&pd));
            // Counterfactuals with the same amount moved M (LITERATURA_DESIGUALDAD.md §c): over the same flows, valid
            // because model v1 has no income→consumption feedback.
            let moved = 0.5 * inc_b.iter().zip(&inc_d).map(|(b, d)| (d - b).abs()).sum::<f64>();
            // What each adult puts up for distribution with DL: profit of their firms and the wage fraction of
            // `wage_dist`.
            let dist_i: Vec<f64> = (0..adults.len()).map(|i| (base_extra[i] - dl_extra[i] + wage_out[i]).max(0.0) * annual).collect();
            let owners_total: f64 = dist_i.iter().sum();
            let m = moved.min(owners_total);
            let n_ad = adults.len() as f64;
            // Takes M from those who distribute with DL, in proportion to what they distribute.
            let take_owners = |v: &mut Vec<f64>| {
                if owners_total > 0.0 {
                    for i in 0..v.len() {
                        v[i] -= m * dist_i[i] / owners_total;
                    }
                }
            };
            // 1. Citizen's dividend: tax on profits, equal per adult.
            let mut c_div = inc_b.clone();
            take_owners(&mut c_div);
            c_div.iter_mut().for_each(|x| *x += m / n_ad);
            // 2. Progressive tax on the excess over the median, returned as a lump sum.
            let mut c_tax = inc_b.clone();
            let med_a = median(&inc_b);
            let excess: f64 = inc_b.iter().map(|&x| (x - med_a).max(0.0)).sum::<f64>().max(1e-9);
            let rate = (m / excess).min(1.0);
            let refund = rate * excess / n_ad;
            c_tax.iter_mut().for_each(|x| *x += refund - (*x - med_a).max(0.0) * rate);
            // 3. Profit sharing with the employees of each firm, by wage.
            let mut c_share = inc_b.clone();
            take_owners(&mut c_share);
            let bp: f64 = biz_profit.iter().sum::<f64>().max(1e-9);
            let mut undistributed = 0.0;
            for (bi, st) in staff.iter().enumerate() {
                let part = m * biz_profit[bi] / bp;
                let ws: f64 = st.iter().map(|&i| adults[i].wage).sum();
                if ws <= 0.0 {
                    undistributed += part;
                    continue;
                }
                for &i in st {
                    c_share[i] += part * adults[i].wage / ws;
                }
            }
            c_share.iter_mut().for_each(|x| *x += undistributed / n_ad);
            // 4. Consumer cooperative: refund by spending, without transitivity.
            let mut c_coop = inc_b.clone();
            take_owners(&mut c_coop);
            let bsum: f64 = budget.iter().sum::<f64>().max(1e-9);
            c_coop.iter_mut().zip(&budget).for_each(|(x, b)| *x += m * b / bsum);
            let pcs: Vec<Vec<f64>> = [&c_div, &c_tax, &c_share, &c_coop].iter().map(|v| pc(v)).collect();
            let pov = 0.5 * mb; // fixed relative poverty line: 50% of the median without DL
            let mjson = |v: &[f64]| metrics(v, pov);
            let ad_a = adults.iter().filter(|a| on[a.id as usize]).count() as f64 / adults.len() as f64;
            let ad_b = biz.iter().filter(|b| on[b.id as usize]).count() as f64 / biz.len() as f64;
            let ad_g = on[gov as usize] as u8;
            let vol = vol_dl / vol_all.max(1e-9);
            let biz_ids: Vec<AccountId> = biz.iter().map(|b| b.id).collect();
            let part = adults.iter().filter(|a| biz_ids.iter().any(|&j| s.holding(a.id, j).w * 10_000 >= U)).count() as f64
                / adults.len() as f64;
            let selfs: Vec<f64> = biz.iter().map(|b| s.holding(b.id, b.id).w as f64 / U as f64).collect();
            let trp = Instant::now();
            let r = reputation(&s);
            let t_rep = trp.elapsed().as_secs_f64();
            let rt: f64 = r.iter().map(|&x| x as f64).sum::<f64>().max(1.0);
            let mut rs: Vec<f64> = r.iter().map(|&x| x as f64 / rt).collect();
            let gen_share = rs[genesis as usize];
            // Reputation by group: people, firms, government, external accounts.
            let rep_p: f64 = adults.iter().map(|a| rs[a.id as usize]).sum();
            let rep_b: f64 = biz.iter().map(|b| rs[b.id as usize]).sum();
            let rep_g = rs[gov as usize];
            let rep_e: f64 = (0..s.len()).filter(|&i| is_ext(i as AccountId)).map(|i| rs[i]).sum();
            if std::env::var("DL_DEBUG").is_ok() {
                let mut ix: Vec<usize> = (0..rs.len()).collect();
                ix.sort_by(|&a, &b| rs[b].total_cmp(&rs[a]));
                eprintln!("rep top: {:?}", ix[..8].iter().map(|&i| (i, rs[i])).collect::<Vec<_>>());
            }
            let syb: Option<f64> = (!sybils.is_empty()).then(|| sybils.iter().map(|&y| rs[y as usize]).sum());
            rs.sort_unstable_by(|a, b| b.total_cmp(a));
            let top: f64 = rs[..(rs.len() / 10).max(1)].iter().sum();
            let eva = (gain > 1e-9).then(|| fines / gain);
            let cons = if s.check_invariants().is_ok() { 0.0 } else { 1.0 };
            let nnz = s.nnz();
            let secs = t0.elapsed().as_secs_f64();
            let opt = |v: Option<f64>| v.map_or("null".to_string(), |x| format!("{x:.6}"));
            if let Some(t) = tr.as_mut() {
                t.frame(FrameIn {
                    day,
                    annual,
                    s: &s,
                    kept: &kept,
                    od: od.as_deref().unwrap_or(&[]),
                    adults: &adults,
                    biz: &biz,
                    hh_adults: &hh_adults,
                    hh_size: &hh_size,
                    on: &on,
                    base_extra: &base_extra,
                    dl_extra: &dl_extra,
                    own_self: &own_self,
                    gov_self,
                    soe_base,
                    soe_direct,
                    pb: &pb,
                    pd: &pd,
                    mb,
                    gini_b: gb,
                    gini_d: gd,
                    leak,
                    rep: [rep_p, rep_b, rep_g, rep_e, gen_share, syb.unwrap_or(0.0)],
                    eva: eva.unwrap_or(0.0),
                    cf: [gini(&pcs[0]), gini(&pcs[1]), gini(&pcs[2]), gini(&pcs[3])],
                });
            }
            (soe_base, soe_direct) = (0.0, 0.0);
            let row = format!(
                "{{\"day\":{day},\"cons\":{cons},\"gini\":{:.6},\"med\":{:.6},\"part\":{part:.6},\"self\":{:.6},\"top\":{top:.6},\"gen\":{gen_share:.6},\"syb\":{},\"eva\":{},\"gini_base\":{gb:.6},\"gini_dl\":{gd:.6},\"med_base\":{mb:.2},\"med_dl\":{md:.2},\"leak\":{leak:.6},\"gov_kept\":{gov_kept:.6},\"nnz\":{nnz},\"entries_mean\":{:.2},\"secs\":{secs:.1},\"rep_persons\":{rep_p:.6},\"rep_biz\":{rep_b:.6},\"rep_gov\":{rep_g:.6},\"rep_ext\":{rep_e:.6},\"moved\":{m:.0},\"adopt_adults\":{ad_a:.4},\"adopt_biz\":{ad_b:.4},\"adopt_gov\":{ad_g},\"dl_volume\":{vol:.4},\"base\":{},\"dl\":{},\"cf_div\":{},\"cf_tax\":{},\"cf_share\":{},\"cf_coop\":{}}}",
                gb - gd,
                md / mb - 1.0,
                median(&selfs),
                opt(syb),
                opt(eva),
                nnz as f64 / s.len() as f64,
                mjson(&pb),
                mjson(&pd),
                mjson(&pcs[0]),
                mjson(&pcs[1]),
                mjson(&pcs[2]),
                mjson(&pcs[3])
            );
            if !series.is_empty() {
                series.push(',');
            }
            series.push_str(&row);
            let _ = writeln!(
                csv,
                "{day},{cons},{:.6},{:.6},{part:.6},{:.6},{top:.6},{gen_share:.6},{},{},{gb:.6},{gd:.6},{mb:.2},{md:.2},{leak:.6},{gov_kept:.6},{nnz},{:.2},{secs:.1},{:.6},{:.6},{:.6},{:.6},{m:.0}",
                gb - gd,
                md / mb - 1.0,
                median(&selfs),
                opt(syb),
                opt(eva),
                nnz as f64 / s.len() as f64,
                gini(&pcs[0]),
                gini(&pcs[1]),
                gini(&pcs[2]),
                gini(&pcs[3])
            );
            eprintln!("{}: day {day}, nnz {nnz}, {secs:.0}s (purchases {t_buy:.1}s, firms {t_biz:.1}s, cascade {t_cas:.1}s, reputation {t_rep:.1}s)", file.display());
            (t_buy, t_biz) = (0.0, 0.0);
            profit.iter_mut().for_each(|p| *p = 0.0);
            base_extra.iter_mut().for_each(|p| *p = 0.0);
            dl_extra.iter_mut().for_each(|p| *p = 0.0);
            biz_profit.iter_mut().for_each(|p| *p = 0.0);
            wage_out.iter_mut().for_each(|p| *p = 0.0);
            (vol_dl, vol_all) = (0.0, 0.0);
            window_start = day + 1;
        }
    }
    let json = format!(
        "{{\"name\":\"{}\",\"variant\":\"xmin{x_min}_xag{}_s{seed}\",\"params\":{{\"seed\":{seed},\"x_min\":{x_min},\"x_ag\":{},\"dust_min\":{},\"adults\":{},\"households\":{},\"businesses\":{},\"days\":{}}},\"series\":[{series}]}}",
        sc.name,
        x_ag as f64 / X_SCALE as f64,
        x_ag as f64 / X_SCALE as f64,
        sc.dl.dust_min,
        adults.len(),
        n_hh,
        biz.len(),
        sc.days
    );
    fs::write(format!("{}.json", file.display()), json).unwrap();
    fs::write(format!("{}.csv", file.display()), csv).unwrap();
    if let Some(t) = tr {
        fs::write(format!("{}.trace.json", file.display()), t.finish()).unwrap();
    }
}

/// Floating-point cascade distribution of all incomes at once: each account keeps its self-ownership and passes the
/// rest to its owners according to `W[·][j]`, until what circulates is < 10⁻⁹ of the total or the hops run out.
fn cascade_all(s: &State, income: &[f64], max_hops: usize) -> Vec<f64> {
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
                if j as usize == i {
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

fn gini(v: &[f64]) -> f64 {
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

fn median(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    x[x.len() / 2]
}

/// Inequality metrics (LITERATURA_DESIGUALDAD.md §b) on per capita income, as a JSON object.
fn metrics(v: &[f64], pov_line: f64) -> String {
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
    format!(
        "{{\"gini\":{:.6},\"mm\":{:.4},\"b20\":{b20:.4},\"b40\":{b40:.4},\"t10\":{t10:.4},\"t1\":{t1:.4},\"palma\":{:.4},\"atk1\":{:.4},\"theil\":{theil:.4},\"pov\":{pov:.4},\"mean\":{mean:.0}}}",
        gini(&x),
        x[n / 2] / mean,
        t10 / b40.max(1e-9),
        1.0 - geo / mean
    )
}

// ---------- Trace for the viewer (viewer/index.html) ----------
//
// Classes: D1..D10 (households by decile of per capita income without profits, fixed at the start), one sector per
// `kind`, G (government), X (external sector: income and suppliers) and O (genesis and Sybils). Sources of the
// cascade: each sector, X (margin of suppliers), G, P (wages with `wage_dist`) and O. Amounts are for the window
// unless marked annual.

struct TraceSetup<'a> {
    sc: &'a Scenario,
    x_min: f64,
    x_ag: f64,
    seed: u64,
    gov: AccountId,
    ext0: AccountId,
    n_ext: usize,
    adults: &'a [Adult],
    biz: &'a [Biz],
    hh_adults: &'a [Vec<usize>],
    hh_size: &'a [f64],
    remit: &'a [f64],
    transfer: f64,
    subsist: &'a [f64],
    pop_cum: &'a [Vec<f64>],
    by_kind: &'a [Vec<usize>],
    staff: &'a [Vec<usize>],
    n_acc: usize,
}

struct FrameIn<'a> {
    day: usize,
    annual: f64,
    s: &'a State,
    kept: &'a [f64],
    od: &'a [f64],
    adults: &'a [Adult],
    biz: &'a [Biz],
    hh_adults: &'a [Vec<usize>],
    hh_size: &'a [f64],
    on: &'a [bool],
    base_extra: &'a [f64],
    dl_extra: &'a [f64],
    own_self: &'a [f64],
    gov_self: f64,
    soe_base: f64,
    soe_direct: f64,
    pb: &'a [f64],
    pd: &'a [f64],
    mb: f64,
    gini_b: f64,
    gini_d: f64,
    leak: f64,
    rep: [f64; 6],
    eva: f64,
    cf: [f64; 4],
}

struct Follow {
    role: &'static str,
    acc: AccountId,
    buys: u32,
    sells: u32,
    new_rel: u32,
    fines: f64,
}

struct Tracer {
    k: usize,
    c: usize,
    g: usize,
    ns: usize,
    cls: Vec<u16>,
    dest: Vec<u16>,
    src: Vec<u8>,
    a0: AccountId,
    na: usize,
    b0: AccountId,
    nb: usize,
    gov: AccountId,
    ext0: AccountId,
    n_ext: usize,
    hh_dec: Vec<usize>,
    self_to_owner: bool,
    static_gov: f64,
    wages: f64,
    subsist: f64,
    rng: ChaCha8Rng,
    buy: Vec<f64>,
    buy_dl: Vec<f64>,
    deals: Vec<u32>,
    newrel: Vec<u32>,
    sec: Vec<[f64; 6]>,
    base_pf: Vec<f64>,
    direct: Vec<f64>,
    biz_w: Vec<[f64; 4]>,
    ema: Vec<f64>,
    ev: Vec<String>,
    ev_seen: u64,
    fev: Vec<String>,
    fines_w: f64,
    follow: Vec<Follow>,
    follow_ix: HashMap<AccountId, usize>,
    sample: Vec<AccountId>,
    sample_ix: HashMap<AccountId, usize>,
    frames: Vec<String>,
    hh_frames: Vec<String>,
    graphs: Vec<String>,
    meta: String,
}

/// Compact number for JSON: integers from 100 up, otherwise 4 decimals without trailing zeros.
fn jn(x: f64) -> String {
    if !x.is_finite() {
        return "0".into();
    }
    if x.abs() >= 100.0 {
        return format!("{:.0}", x);
    }
    let s = format!("{:.4}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" || s == "-0" { "0".into() } else { s.to_string() }
}
fn ja(v: &[f64]) -> String {
    format!("[{}]", v.iter().map(|&x| jn(x)).collect::<Vec<_>>().join(","))
}
fn ju<T: std::fmt::Display>(v: &[T]) -> String {
    format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))
}
fn jstr(v: &[String]) -> String {
    format!("[{}]", v.join(","))
}

impl Tracer {
    fn new(t: TraceSetup) -> Tracer {
        let sc = t.sc;
        let k = sc.kinds.len();
        let c = 13 + k;
        let (g, x, o) = (10 + k, 11 + k, 12 + k);
        let ns = k + 4;
        let a0 = t.adults[0].id;
        let b0 = t.biz[0].id;
        let (na, nb) = (t.adults.len(), t.biz.len());
        let n_hh = t.hh_size.len();
        // Decile of each household by per capita income before profits.
        let pre: Vec<f64> = (0..n_hh)
            .map(|h| (t.hh_adults[h].iter().map(|&i| t.adults[i].wage).sum::<f64>() + t.remit[h] + t.transfer + t.subsist[h]) / t.hh_size[h])
            .collect();
        let mut ord: Vec<usize> = (0..n_hh).collect();
        ord.sort_by(|&a, &b| pre[a].total_cmp(&pre[b]));
        let mut hh_dec = vec![0usize; n_hh];
        for (r, &h) in ord.iter().enumerate() {
            hh_dec[h] = (r * 10 / n_hh).min(9);
        }
        let mut cls = vec![o as u16; t.n_acc];
        let mut src = vec![(k + 3) as u8; t.n_acc];
        cls[t.gov as usize] = g as u16;
        src[t.gov as usize] = (k + 1) as u8;
        for e in 0..t.n_ext {
            cls[t.ext0 as usize + e] = x as u16;
            src[t.ext0 as usize + e] = k as u8;
        }
        for a in t.adults {
            cls[a.id as usize] = hh_dec[a.hh] as u16;
            src[a.id as usize] = (k + 2) as u8;
        }
        for b in t.biz {
            cls[b.id as usize] = (10 + b.kind) as u16;
            src[b.id as usize] = b.kind as u8;
        }
        let mut dest = cls.clone();
        if sc.dl.self_to_owner {
            for b in t.biz {
                dest[b.id as usize] = b.owner.map_or(g as u16, |o| cls[t.adults[o].id as usize]);
            }
        }
        let pop: Vec<f64> = t
            .biz
            .iter()
            .enumerate()
            .map(|(bi, b)| {
                let pos = t.by_kind[b.kind].iter().position(|&x| x == bi).unwrap();
                t.pop_cum[b.kind][pos] - if pos > 0 { t.pop_cum[b.kind][pos - 1] } else { 0.0 }
            })
            .collect();
        let kind_ix = |name: &str| sc.kinds.iter().position(|kd| kd.kind == name);
        let top_of = |kk: Option<usize>| kk.and_then(|kk| t.by_kind[kk].iter().copied().max_by(|&a, &b| pop[a].total_cmp(&pop[b])));
        let biz_of = |id: AccountId| (id >= b0 && ((id - b0) as usize) < nb).then(|| (id - b0) as usize);
        let mut follow: Vec<Follow> = Vec::new();
        let mut add = |role: &'static str, acc: AccountId| {
            if !follow.iter().any(|f| f.acc == acc) {
                follow.push(Follow { role, acc, buys: 0, sells: 0, new_rel: 0, fines: 0.0 });
            }
        };
        // Mele: a fisher employed in local fishing, from the lowest decile possible.
        let fish = kind_ix("pesca_local");
        let mele = (0..na)
            .filter(|&i| t.adults[i].employer.and_then(biz_of).is_some_and(|b| Some(t.biz[b].kind) == fish))
            .min_by_key(|&i| (hh_dec[t.adults[i].hh], i));
        if let Some(m) = mele {
            add("mele", t.adults[m].id);
            add("mele_boss", t.adults[m].employer.unwrap());
        }
        if let Some(b) = top_of(kind_ix("almacen")) {
            add("store", t.biz[b].id);
            if let Some(o) = t.biz[b].owner {
                add("store_owner", t.adults[o].id);
            }
        }
        if let Some(i) = (0..na).find(|&i| t.adults[i].employer == Some(t.gov) && hh_dec[t.adults[i].hh] == 5) {
            add("taufa", t.adults[i].id);
        }
        if let Some(i) = (0..na).find(|&i| t.adults[i].employer.is_none() && hh_dec[t.adults[i].hh] == 0 && t.remit[t.adults[i].hh] == 0.0) {
            add("losa", t.adults[i].id);
        }
        for (role, name) in [("builder", "construccion"), ("cafe", "servicios"), ("soe", "empresas_publicas")] {
            if let Some(b) = top_of(kind_ix(name)) {
                add(role, t.biz[b].id);
            }
        }
        add("gov", t.gov);
        add("fleet", t.ext0);
        let follow_ix = follow.iter().enumerate().map(|(i, f)| (f.acc, i)).collect();

        // Sample of the graph: followed accounts, government, external income sources, top 4 firms per sector and
        // their owners, 13 adults per decile.
        let mut rng = ChaCha8Rng::seed_from_u64(t.seed ^ 0x7ace_7ace);
        let mut sample: Vec<AccountId> = follow.iter().map(|f| f.acc).collect();
        let push = |v: &mut Vec<AccountId>, a: AccountId| {
            if !v.contains(&a) {
                v.push(a);
            }
        };
        push(&mut sample, t.gov);
        for e in 0..5.min(t.n_ext) {
            push(&mut sample, t.ext0 + e as AccountId);
        }
        for kk in 0..k {
            let mut v = t.by_kind[kk].clone();
            v.sort_by(|&a, &b| pop[b].total_cmp(&pop[a]));
            for &b in v.iter().take(4) {
                push(&mut sample, t.biz[b].id);
                if let Some(o) = t.biz[b].owner {
                    push(&mut sample, t.adults[o].id);
                }
            }
        }
        for d in 0..10 {
            let pool: Vec<usize> = (0..na).filter(|&i| hh_dec[t.adults[i].hh] == d).collect();
            if pool.is_empty() {
                continue;
            }
            for _ in 0..13 {
                push(&mut sample, t.adults[pool[rng.random_range(0..pool.len())]].id);
            }
        }
        let sample_ix = sample.iter().enumerate().map(|(i, &a)| (a, i)).collect();

        let wages: f64 = t.adults.iter().map(|a| a.wage).sum();
        let subsist: f64 = t.subsist.iter().sum();
        let static_gov = sc.ext.fishing + sc.ext.dottv + sc.ext.trust_fund + sc.ext.grants;
        let mut tr = Tracer {
            k,
            c,
            g,
            ns,
            cls,
            dest,
            src,
            a0,
            na,
            b0,
            nb,
            gov: t.gov,
            ext0: t.ext0,
            n_ext: t.n_ext,
            hh_dec,
            self_to_owner: sc.dl.self_to_owner,
            static_gov,
            wages,
            subsist,
            rng,
            buy: vec![0.0; c * k],
            buy_dl: vec![0.0; c * k],
            deals: vec![0; c * k],
            newrel: vec![0; c * k],
            sec: vec![[0.0; 6]; k],
            base_pf: vec![0.0; k * c],
            direct: vec![0.0; k * c],
            biz_w: vec![[0.0; 4]; nb],
            ema: vec![0.0; nb],
            ev: Vec::new(),
            ev_seen: 0,
            fev: Vec::new(),
            fines_w: 0.0,
            follow,
            follow_ix,
            sample,
            sample_ix,
            frames: Vec::new(),
            hh_frames: Vec::new(),
            graphs: Vec::new(),
            meta: String::new(),
        };

        // Metadata.
        let kinds: Vec<String> = sc
            .kinds
            .iter()
            .enumerate()
            .map(|(kk, kd)| {
                format!(
                    "{{\"name\":\"{}\",\"public\":{},\"count\":{},\"employees\":{},\"margin\":{},\"import\":{},\"spend\":{},\"gov_share\":{}}}",
                    kd.kind,
                    kd.public,
                    t.by_kind[kk].len(),
                    t.staff.iter().zip(t.biz).filter(|(_, b)| b.kind == kk).map(|(s, _)| s.len()).sum::<usize>(),
                    jn(kd.margin),
                    jn(kd.import_share),
                    jn(kd.spend_share),
                    jn(kd.gov_share)
                )
            })
            .collect();
        let mut classes: Vec<String> = (1..=10).map(|d| format!("\"D{d}\"")).collect();
        classes.extend(sc.kinds.iter().map(|kd| format!("\"{}\"", kd.kind)));
        classes.extend(["G", "X", "O"].iter().map(|s| format!("\"{s}\"")));
        let mut srcs: Vec<String> = sc.kinds.iter().map(|kd| format!("\"{}\"", kd.kind)).collect();
        srcs.extend(["X", "G", "P", "O"].iter().map(|s| format!("\"{s}\"")));
        let emp: Vec<i64> = t
            .adults
            .iter()
            .map(|a| match a.employer {
                None => -1,
                Some(e) if e == t.gov => -2,
                Some(e) => biz_of(e).map_or(-1, |b| b as i64),
            })
            .collect();
        let adopt = match &sc.adopt {
            None => "null".to_string(),
            Some(ad) => format!(
                "{{\"p0\":{},\"biz0\":{},\"gov\":{},\"payroll_norm\":{},\"theta\":[{},{}],\"rich_resist\":{}}}",
                jn(ad.p0),
                jn(ad.biz0),
                ad.gov,
                ad.payroll_norm,
                jn(ad.theta_min),
                jn(ad.theta_max),
                jn(ad.rich_resist)
            ),
        };
        let wages_gov: f64 = t.adults.iter().filter(|a| a.employer == Some(t.gov)).map(|a| a.wage).sum();
        let follow_js = tr.follow.iter().map(|f| format!("{{\"role\":\"{}\",\"ref\":\"{}\"}}", f.role, tr.rf(f.acc))).collect::<Vec<_>>().join(",");
        let sample_js = tr.sample.iter().map(|&a| format!("\"{}\"", tr.rf(a))).collect::<Vec<_>>().join(",");
        let mut m = String::new();
        let _ = write!(
            m,
            "{{\"v\":1,\"name\":\"{}\",\"seed\":{},\"x_min\":{},\"x_ag\":{},\"reserve\":{},\"rk\":{},\"capital_sales\":{},\"self_to_owner\":{},\"wage_dist\":{},\"days\":{},\"every\":{},\"adopt\":{adopt},",
            sc.name,
            t.seed,
            jn(t.x_min),
            jn(t.x_ag),
            jn(sc.dl.reserve),
            jn(sc.dl.rk),
            jn(sc.dl.capital_sales),
            sc.dl.self_to_owner,
            jn(sc.hh.wage_dist),
            sc.days,
            sc.sample_every
        );
        let _ = write!(
            m,
            "\"kinds\":{},\"classes\":{},\"src\":{},\"hh\":{{\"size\":{},\"dec\":{},\"remit\":{}}},\"adults\":{{\"hh\":{},\"emp\":{},\"wage\":{}}},",
            jstr(&kinds),
            jstr(&classes),
            jstr(&srcs),
            ja(t.hh_size),
            ju(&tr.hh_dec),
            ja(&t.remit.iter().map(|x| x.round()).collect::<Vec<_>>()),
            ju(&t.adults.iter().map(|a| a.hh).collect::<Vec<_>>()),
            ju(&emp),
            ja(&t.adults.iter().map(|a| a.wage.round()).collect::<Vec<_>>())
        );
        let _ = write!(
            m,
            "\"biz\":{{\"kind\":{},\"owner\":{},\"pop\":{},\"emp\":{},\"evade\":{}}},",
            ju(&t.biz.iter().map(|b| b.kind).collect::<Vec<_>>()),
            ju(&t.biz.iter().map(|b| b.owner.map_or(-1, |o| o as i64)).collect::<Vec<_>>()),
            ja(&pop),
            ju(&t.staff.iter().map(|s| s.len()).collect::<Vec<_>>()),
            ja(&t.biz.iter().map(|b| b.evade).collect::<Vec<_>>())
        );
        let _ = write!(
            m,
            "\"static\":{{\"wages\":{},\"wages_gov\":{},\"transfers\":{},\"remit\":{},\"fishing\":{},\"dottv\":{},\"trust\":{},\"grants\":{},\"gov_purch\":{},\"subsist\":{}}},\"follow\":[{follow_js}],\"sample\":[{sample_js}]}}",
            jn(wages),
            jn(wages_gov),
            jn(sc.gov.transfers),
            jn(sc.ext.remittances),
            jn(sc.ext.fishing),
            jn(sc.ext.dottv),
            jn(sc.ext.trust_fund),
            jn(sc.ext.grants),
            jn(sc.gov.purchases),
            jn(subsist)
        );
        tr.meta = m;
        tr
    }

    fn cls_of(&self, id: AccountId) -> usize {
        self.cls.get(id as usize).map_or(self.c - 1, |&c| c as usize)
    }
    fn dest_of(&self, id: AccountId) -> usize {
        self.dest.get(id as usize).map_or(self.c - 1, |&c| c as usize)
    }
    fn src_of(&self, n: usize) -> Vec<u8> {
        (0..n).map(|i| self.src.get(i).copied().unwrap_or((self.k + 3) as u8)).collect()
    }
    fn biz_ix(&self, id: AccountId) -> Option<usize> {
        (id >= self.b0 && ((id - self.b0) as usize) < self.nb).then(|| (id - self.b0) as usize)
    }
    fn adult_ix(&self, id: AccountId) -> Option<usize> {
        (id >= self.a0 && ((id - self.a0) as usize) < self.na).then(|| (id - self.a0) as usize)
    }
    /// Short reference of an account: a<adult>, b<firm>, g, x<external>, o.
    fn rf(&self, id: AccountId) -> String {
        if let Some(i) = self.adult_ix(id) {
            format!("a{i}")
        } else if let Some(b) = self.biz_ix(id) {
            format!("b{b}")
        } else if id == self.gov {
            "g".into()
        } else if id >= self.ext0 && ((id - self.ext0) as usize) < self.n_ext {
            format!("x{}", id - self.ext0)
        } else {
            "o".into()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn buy(&mut self, day: usize, a: AccountId, b: AccountId, k: usize, amt: f64, dl: bool, new: bool) {
        let ix = self.cls_of(a) * self.k + k;
        self.buy[ix] += amt;
        if dl {
            self.buy_dl[ix] += amt;
            self.deals[ix] += 1;
        }
        if let Some(&f) = self.follow_ix.get(&a) {
            self.follow[f].buys += 1;
            self.follow[f].new_rel += new as u32;
        }
        if let Some(&f) = self.follow_ix.get(&b) {
            self.follow[f].sells += 1;
            self.follow[f].new_rel += new as u32;
        }
        if new {
            self.newrel[ix] += 1;
            // Reservoir sample of up to 40 new relationships per frame (own RNG: does not alter the simulation).
            self.ev_seen += 1;
            let e = format!("[{day},\"{}\",\"{}\",{}]", self.rf(a), self.rf(b), jn(amt));
            if self.ev.len() < 40 {
                self.ev.push(e);
            } else {
                let r = self.rng.random_range(0..self.ev_seen) as usize;
                if r < 40 {
                    self.ev[r] = e;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn biz_day(&mut self, bi: usize, k: usize, sales: f64, imports: f64, p: f64, evaded: f64, normal: f64, on: bool, oc: usize) {
        let declared = if on { p - evaded - normal } else { 0.0 };
        let ev = if on { evaded } else { 0.0 };
        let sec = &mut self.sec[k];
        sec[0] += sales;
        sec[1] += imports;
        sec[2] += p;
        sec[3] += ev;
        sec[4] += normal;
        sec[5] += declared;
        self.base_pf[k * self.c + oc] += p;
        self.direct[k * self.c + oc] += evaded + normal;
        let w = &mut self.biz_w[bi];
        w[0] += sales;
        w[1] += p;
        w[2] += declared;
        w[3] += ev;
    }

    fn fine(&mut self, day: usize, b: AccountId, reporter: AccountId, amt: f64) {
        self.fines_w += amt;
        if let Some(&f) = self.follow_ix.get(&b) {
            self.follow[f].fines += amt;
        }
        if self.fev.len() < 20 {
            self.fev.push(format!("[{day},\"{}\",\"{}\",{}]", self.rf(b), self.rf(reporter), jn(amt)));
        }
    }

    fn frame(&mut self, f: FrameIn) {
        let (k, c, ns, an) = (self.k, self.c, self.ns, f.annual);
        let n = f.s.len();
        let u = U as f64;
        // Annualized profit per firm (moving average), to value shares.
        for bi in 0..self.nb {
            let pa = self.biz_w[bi][1] * an;
            self.ema[bi] = if self.frames.is_empty() { pa } else { 0.7 * self.ema[bi] + 0.3 * pa };
        }
        // Cascade by source → destination class (a firm's self-ownership goes to its owner with `self_to_owner`).
        let mut cas = vec![0.0f64; ns * c];
        if !f.od.is_empty() {
            for i in 0..n {
                let d = self.dest_of(i as AccountId);
                for sx in 0..ns {
                    cas[sx * c + d] += f.od[i * ns + sx];
                }
            }
        }
        // Aggregate ownership, owners of firms and valued share of each adult.
        let mut own = vec![0.0f64; c * c];
        let mut holders = vec![0u32; self.nb];
        let mut stake_d = vec![0.0f64; self.na];
        let mut stake_b = vec![0.0f64; self.na];
        let mut owners_of: Vec<Vec<(AccountId, i64)>> = vec![Vec::new(); self.follow.len()];
        for (i, acc) in f.s.accounts.iter().enumerate() {
            let hc = self.cls_of(i as AccountId);
            let ai = self.adult_ix(i as AccountId);
            for (&j, h) in &acc.holdings {
                own[hc * c + self.cls_of(j)] += h.w as f64 / u;
                if let Some(bj) = self.biz_ix(j) {
                    if j as usize != i {
                        holders[bj] += 1;
                        if let Some(ai) = ai {
                            stake_d[ai] += h.w as f64 / u * self.ema[bj];
                        }
                    } else if self.self_to_owner {
                        if let Some(o) = f.biz[bj].owner {
                            stake_d[o] += h.w as f64 / u * self.ema[bj];
                        }
                    }
                }
                if j as usize != i {
                    if let Some(&fx) = self.follow_ix.get(&j) {
                        owners_of[fx].push((i as AccountId, h.w));
                    }
                }
            }
        }
        let mut ncls = vec![0.0f64; c];
        for i in 0..n {
            ncls[self.cls_of(i as AccountId)] += 1.0;
        }
        for hc in 0..c {
            for ic in 0..c {
                own[hc * c + ic] /= ncls[ic].max(1.0);
            }
        }
        for (bi, b) in f.biz.iter().enumerate() {
            if let Some(o) = b.owner {
                stake_b[o] += self.ema[bi];
            }
        }
        // Property income per adult (annual): without DL, the profit of their firms; with DL, the direct part +
        // cascade. (With `wage_dist` > 0 the cascade of wages also counts here.)
        let own_b: Vec<f64> = (0..self.na).map(|i| f.base_extra[i] * an).collect();
        let own_d: Vec<f64> = (0..self.na).map(|i| (f.dl_extra[i] + f.kept[f.adults[i].id as usize] + f.own_self[i]) * an).collect();
        let n_hh = f.pb.len();
        let tot_b: f64 = (0..n_hh).map(|h| f.pb[h] * f.hh_size[h]).sum::<f64>().max(1e-9);
        let tot_d: f64 = (0..n_hh).map(|h| f.pd[h] * f.hh_size[h]).sum::<f64>().max(1e-9);
        let pov = 0.5 * f.mb;
        let pov_r = |v: &[f64]| v.iter().filter(|&&x| x < pov).count() as f64 / v.len() as f64;
        // By decile: per capita without/with DL (mean over households), per capita property without/with DL,
        // adoption, per capita wage.
        let mut dec = vec![[0.0f64; 8]; 10];
        for h in 0..n_hh {
            let d = &mut dec[self.hh_dec[h]];
            d[0] += f.pb[h];
            d[1] += f.pd[h];
            d[6] += 1.0;
            d[7] += f.hh_size[h];
            for &i in &f.hh_adults[h] {
                d[2] += own_b[i];
                d[3] += own_d[i];
                d[4] += f.on[f.adults[i].id as usize] as u8 as f64;
                d[5] += f.adults[i].wage;
            }
        }
        let mut ad_n = [0.0f64; 10];
        for a in f.adults {
            ad_n[self.hh_dec[a.hh]] += 1.0;
        }
        let mut decf = Vec::with_capacity(60);
        for (di, d) in dec.iter().enumerate() {
            let (nh, np) = (d[6].max(1.0), d[7].max(1.0));
            decf.extend([d[0] / nh, d[1] / nh, d[2] / np, d[3] / np, d[4] / ad_n[di].max(1.0), d[5] / np]);
        }
        // By sector: sales, imports, profit, evaded, r·K, declared; adoption, median self-ownership, mean owners.
        let mut secx = Vec::with_capacity(k * 9);
        for kk in 0..k {
            let ids: Vec<usize> = (0..self.nb).filter(|&b| f.biz[b].kind == kk).collect();
            let on_ids: Vec<usize> = ids.iter().copied().filter(|&b| f.on[f.biz[b].id as usize]).collect();
            let mut selfs: Vec<f64> = on_ids.iter().map(|&b| f.s.holding(f.biz[b].id, f.biz[b].id).w as f64 / u).collect();
            selfs.sort_by(f64::total_cmp);
            let med = if selfs.is_empty() { 1.0 } else { selfs[selfs.len() / 2] };
            let hold = ids.iter().map(|&b| holders[b] as f64).sum::<f64>() / (ids.len().max(1) as f64);
            let s = self.sec[kk];
            secx.extend([s[0], s[1], s[2], s[3], s[4], s[5], on_ids.len() as f64 / ids.len().max(1) as f64, med, hold]);
        }
        // Government (annual): fixed external income + profit of public companies without DL; with DL, the direct
        // part, its self-ownership and the cascade.
        let gov_b = self.static_gov + f.soe_base * an;
        let gov_d = self.static_gov + (f.soe_direct + f.gov_self + f.kept[self.gov as usize]) * an;
        let profit_sum: f64 = self.sec.iter().map(|s| s[2]).sum();
        let gdp = self.wages + profit_sum * an + self.subsist;
        let ad_a = f.adults.iter().filter(|a| f.on[a.id as usize]).count() as f64 / self.na as f64;
        let ad_b = f.biz.iter().filter(|b| f.on[b.id as usize]).count() as f64 / self.nb as f64;
        // Followed accounts.
        let mut fl = Vec::with_capacity(self.follow.len());
        for (fx, fo) in self.follow.iter().enumerate() {
            let id = fo.acc;
            let acc = &f.s.accounts[id as usize];
            let selfw = acc.holdings.get(&id).map_or(0, |h| h.w) as f64 / u;
            let mut hold: Vec<(AccountId, i64)> = acc.holdings.iter().filter(|&(&j, _)| j != id).map(|(&j, h)| (j, h.w)).collect();
            hold.sort_by(|a, b| b.1.cmp(&a.1));
            let mut ow = owners_of[fx].clone();
            ow.sort_by(|a, b| b.1.cmp(&a.1));
            let mut ow_cls = vec![0.0f64; c];
            for &(i, w) in &ow {
                ow_cls[self.cls_of(i)] += w as f64 / u;
            }
            let top = |v: &[(AccountId, i64)]| v.iter().take(6).map(|&(j, w)| format!("[\"{}\",{}]", self.rf(j), jn(w as f64 / u))).collect::<Vec<_>>().join(",");
            let src: Vec<f64> = if f.od.is_empty() { vec![] } else { (0..ns).map(|sx| f.od[id as usize * ns + sx] * an).collect() };
            let mut extra = String::new();
            if let Some(ai) = self.adult_ix(id) {
                let a = &f.adults[ai];
                let _ = write!(
                    extra,
                    ",\"ib\":{},\"id\":{},\"ob\":{},\"od\":{},\"direct\":{},\"self\":{},\"stb\":{},\"std\":{}",
                    jn(a.wage + own_b[ai]),
                    jn(a.wage + own_d[ai]),
                    jn(own_b[ai]),
                    jn(own_d[ai]),
                    jn(f.dl_extra[ai] * an),
                    jn(f.own_self[ai] * an),
                    jn(stake_b[ai]),
                    jn(stake_d[ai])
                );
            } else if let Some(bi) = self.biz_ix(id) {
                let w = self.biz_w[bi];
                let _ = write!(extra, ",\"sales\":{},\"p\":{},\"decl\":{},\"ev\":{},\"hold_n\":{}", jn(w[0] * an), jn(w[1] * an), jn(w[2] * an), jn(w[3] * an), holders[bi]);
            } else if id == self.gov {
                let _ = write!(extra, ",\"rb\":{},\"rd\":{}", jn(gov_b), jn(gov_d));
            }
            fl.push(format!(
                "{{\"on\":{},\"selfw\":{},\"kept\":{},\"nh\":{},\"no\":{},\"hold\":[{}],\"owners\":[{}],\"ocls\":{},\"src\":{},\"buys\":{},\"sells\":{},\"nr\":{},\"fines\":{}{extra}}}",
                f.on.get(id as usize).copied().unwrap_or(true) as u8,
                jn(selfw),
                jn(f.kept[id as usize] * an),
                hold.len(),
                ow.len(),
                top(&hold),
                top(&ow),
                ja(&ow_cls),
                ja(&src),
                fo.buys,
                fo.sells,
                fo.new_rel,
                jn(fo.fines)
            ));
        }
        let mut fr = String::new();
        let _ = write!(
            fr,
            "{{\"d\":{},\"an\":{},\"gb\":{},\"gd\":{},\"mb\":{},\"md\":{},\"pvb\":{},\"pvd\":{},\"ogb\":{},\"ogd\":{},\"sgb\":{},\"sgd\":{},\"osb\":{},\"osd\":{},",
            f.day,
            jn(an),
            jn(f.gini_b),
            jn(f.gini_d),
            jn(f.mb),
            jn(median(f.pd)),
            jn(pov_r(f.pb)),
            jn(pov_r(f.pd)),
            jn(gini(&own_b)),
            jn(gini(&own_d)),
            jn(gini(&stake_b)),
            jn(gini(&stake_d)),
            jn(own_b.iter().sum::<f64>() / tot_b),
            jn(own_d.iter().sum::<f64>() / tot_d)
        );
        let _ = write!(
            fr,
            "\"gdp\":{},\"gov\":{},\"ad\":{},\"leak\":{},\"rep\":{},\"eva\":{},\"fines\":{},\"cf\":{},\"nnz\":{},\"nrel\":{},",
            jn(gdp),
            ja(&[gov_b, gov_d, f.soe_base * an, (f.soe_direct + f.gov_self) * an, f.kept[self.gov as usize] * an]),
            ja(&[ad_a, ad_b, f.on[self.gov as usize] as u8 as f64]),
            jn(f.leak),
            ja(&f.rep),
            jn(f.eva),
            jn(self.fines_w),
            ja(&f.cf),
            f.s.nnz(),
            f.s.relations.len()
        );
        let _ = write!(
            fr,
            "\"buy\":{},\"buydl\":{},\"deals\":{},\"nr\":{},\"sec\":{},\"bpf\":{},\"dir\":{},\"cas\":{},\"own\":{},\"dec\":{},\"ev\":{},\"fev\":{},\"f\":{}}}",
            ja(&self.buy),
            ja(&self.buy_dl),
            ju(&self.deals),
            ju(&self.newrel),
            ja(&secx),
            ja(&self.base_pf),
            ja(&self.direct),
            ja(&cas),
            ja(&own),
            ja(&decf),
            jstr(&self.ev),
            jstr(&self.fev),
            jstr(&fl)
        );
        // Every 4 frames: per capita income per household and graph of the sample.
        if self.frames.len() % 4 == 0 {
            let ownpc: Vec<f64> = (0..n_hh).map(|h| (f.hh_adults[h].iter().map(|&i| own_d[i]).sum::<f64>() / f.hh_size[h]).round()).collect();
            let on_h: String = (0..n_hh).map(|h| if f.on[f.adults[f.hh_adults[h][0]].id as usize] { '1' } else { '0' }).collect();
            self.hh_frames.push(format!(
                "{{\"d\":{},\"b\":{},\"dl\":{},\"o\":{},\"on\":\"{on_h}\"}}",
                f.day,
                ja(&f.pb.iter().map(|x| x.round()).collect::<Vec<_>>()),
                ja(&f.pd.iter().map(|x| x.round()).collect::<Vec<_>>()),
                ja(&ownpc)
            ));
            let mut edges = Vec::new();
            let mut selfs = Vec::with_capacity(self.sample.len());
            for (si, &a) in self.sample.iter().enumerate() {
                let acc = &f.s.accounts[a as usize];
                selfs.push(acc.holdings.get(&a).map_or(0.0, |h| h.w as f64 / u));
                for (&j, h) in &acc.holdings {
                    if j != a && h.w * 1000 >= U {
                        if let Some(&sj) = self.sample_ix.get(&j) {
                            edges.push(format!("[{si},{sj},{}]", jn(h.w as f64 / u)));
                        }
                    }
                }
            }
            self.graphs.push(format!("{{\"d\":{},\"self\":{},\"e\":[{}]}}", f.day, ja(&selfs), edges.join(",")));
        }
        self.frames.push(fr);
        // Resets the window.
        self.buy.iter_mut().for_each(|x| *x = 0.0);
        self.buy_dl.iter_mut().for_each(|x| *x = 0.0);
        self.deals.iter_mut().for_each(|x| *x = 0);
        self.newrel.iter_mut().for_each(|x| *x = 0);
        self.sec.iter_mut().for_each(|x| *x = [0.0; 6]);
        self.base_pf.iter_mut().for_each(|x| *x = 0.0);
        self.direct.iter_mut().for_each(|x| *x = 0.0);
        self.biz_w.iter_mut().for_each(|x| *x = [0.0; 4]);
        self.ev.clear();
        self.ev_seen = 0;
        self.fev.clear();
        for fo in self.follow.iter_mut() {
            (fo.buys, fo.sells, fo.new_rel, fo.fines) = (0, 0, 0, 0.0);
        }
    }

    fn finish(self) -> String {
        format!(
            "{{\"meta\":{},\n\"frames\":[{}],\n\"hh\":[{}],\n\"graphs\":[{}]}}\n",
            self.meta,
            self.frames.join(",\n"),
            self.hh_frames.join(",\n"),
            self.graphs.join(",\n")
        )
    }
}

/// Like `cascade_all` but separating the origin: `od[i·ns + s]` is what account i keeps of what entered through
/// accounts of source s (`src[j]`). The sum of each row is what `cascade_all` returns.
fn cascade_od(s: &State, income: &[f64], src: &[u8], ns: usize, max_hops: usize) -> Vec<f64> {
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

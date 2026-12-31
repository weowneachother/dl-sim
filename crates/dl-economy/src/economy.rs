//! The economy itself: setup, one day, and the measurement that closes a window of days.

use dl_core::{AccountId, Params, State, U, X_SCALE, reputation};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::{
    scenario::{Adopt, Scenario, to_x},
    stats::{Metrics, cascade_all, cascade_od, gini, median, metrics},
    trace::{FrameIn, TraceSetup, Tracer},
};

/// Account created by `State::new`.
const GENESIS: AccountId = 0;

/// A person aged 15 or over: one account.
#[derive(Clone, Debug)]
pub struct Adult {
    pub id: AccountId,
    /// Index of the household.
    pub hh: usize,
    /// AUD per year.
    pub wage: f64,
    pub employer: Option<AccountId>,
}

/// A firm: one account.
#[derive(Clone, Debug)]
pub struct Biz {
    pub id: AccountId,
    /// Index in `Scenario::kinds`.
    pub kind: usize,
    /// Adult index; `None` = public company (owner: government).
    pub owner: Option<usize>,
    /// Fraction of its profit that it hides.
    pub evade: f64,
}

/// The economy at the end of a window of days. Incomes are annualised, in AUD per person of each household.
#[derive(Clone, Debug)]
pub struct Snapshot {
    /// Last day of the window.
    pub day: usize,
    /// The ledger's invariants hold (every account adds up to 100%).
    pub conserved: bool,
    /// The same economy with all the profit going to the owners.
    pub without_dl: Metrics,
    pub with_dl: Metrics,
    pub median_without_dl: f64,
    pub median_with_dl: f64,
    /// Fraction of adults who own at least 0.01% of some firm.
    pub participation: f64,
    /// Median share of itself that a firm keeps.
    pub self_ownership: f64,
    pub reputation: Reputation,
    /// Fines collected over what evaders gained, since the start. `None` if nobody has gained by evading.
    pub fines_over_gain: Option<f64>,
    /// Fraction of the distributed income that ends up abroad.
    pub leak: f64,
    /// Fraction of the distributed income that ends up with the government.
    pub government_share: f64,
    /// Non-zero entries of the ownership matrix.
    pub entries: usize,
    pub accounts: usize,
    /// AUD per year that change hands because of DL.
    pub moved: f64,
    /// Fraction of adults, and of firms, that use DL.
    pub adults_using: f64,
    pub firms_using: f64,
    pub government_uses: bool,
    /// Fraction of the purchase volume that goes through DL.
    pub volume_share: f64,
    pub counterfactuals: Counterfactuals,
    /// Income of each household, in the order of `Economy::households`.
    pub income_without_dl: Vec<f64>,
    pub income_with_dl: Vec<f64>,
}

/// Shares of the total reputation.
#[derive(Clone, Copy, Debug)]
pub struct Reputation {
    /// The 10% of accounts with the most reputation.
    pub top10: f64,
    pub genesis: f64,
    pub sybils: Option<f64>,
    pub adults: f64,
    pub firms: f64,
    pub government: f64,
    pub external: f64,
}

/// Other ways of moving the same amount of money (LITERATURA_DESIGUALDAD.md §c).
#[derive(Clone, Copy, Debug)]
pub struct Counterfactuals {
    /// Equal dividend per adult.
    pub dividend: Metrics,
    /// Tax on what exceeds the median, returned as a lump sum.
    pub tax: Metrics,
    /// Profit sharing with the employees of each firm.
    pub profit_sharing: Metrics,
    /// Consumer cooperative: refund by spending.
    pub cooperative: Metrics,
}

/// An economy that advances day by day. Same scenario, seed and calls, same results.
pub struct Economy {
    rng: ChaCha8Rng,
    /// The ledger.
    s: State,
    sc: Scenario,
    /// Fraction swapped in each purchase, in `X_SCALE` scale.
    x_ag: i64,
    gov: AccountId,
    fishing: AccountId,
    dottv: AccountId,
    trust: AccountId,
    donors: AccountId,
    diaspora: AccountId,
    suppliers: Vec<AccountId>,
    n_ext: usize,
    hh_size: Vec<f64>,
    hh_adults: Vec<Vec<usize>>,
    adults: Vec<Adult>,
    biz: Vec<Biz>,
    by_kind: Vec<Vec<usize>>,
    pop_cum: Vec<Vec<f64>>,
    remit: Vec<f64>,
    transfer: f64,
    /// Own production and imputed rent per household, AUD/year.
    subsist: Vec<f64>,
    /// Who uses DL, by account.
    on: Vec<bool>,
    /// Adoption threshold of each adult.
    theta_a: Vec<f64>,
    /// Adoption threshold of each firm.
    theta_b: Vec<f64>,
    eligible: Vec<bool>,
    spend_dl: Vec<f64>,
    spend_all: Vec<f64>,
    sales_dl: Vec<f64>,
    sales_all: Vec<f64>,
    /// Wage that entered the distribution address in the window.
    wage_out: Vec<f64>,
    /// Daily purchase budget of each adult.
    budget: Vec<f64>,
    spend_cum: Vec<f64>,
    /// Declared profit per account in the window (enters the cascade).
    profit: Vec<f64>,
    /// AUD/year, to value units in the fine.
    profit_ema: Vec<f64>,
    /// Profit that without DL goes to the owner.
    base_extra: Vec<f64>,
    /// Profit that goes straight to the owner with DL too.
    dl_extra: Vec<f64>,
    /// Profit in the window per private firm (counterfactual of sharing with employees).
    biz_profit: Vec<f64>,
    /// Employees of each firm.
    staff: Vec<Vec<usize>>,
    tr: Option<Tracer>,
    vol_dl: f64,
    vol_all: f64,
    /// Profit of public companies without DL.
    soe_base: f64,
    /// Profit of public companies that goes straight to the government with DL.
    soe_direct: f64,
    fines: f64,
    gain: f64,
    sybils: Vec<AccountId>,
    attacker: Option<usize>,
    /// Last day simulated.
    day: usize,
    /// First day not measured yet.
    window_start: usize,
}

impl Economy {
    /// Uses the first value of `sweep.x_min` and of `sweep.x_ag`.
    ///
    /// # Panics
    /// If the scenario has no households, no `sweep` values, or a reserve above 50%.
    pub fn new(scenario: Scenario, seed: u64) -> Economy {
        let (x_min, x_ag) = (scenario.sweep.x_min[0], scenario.sweep.x_ag[0]);
        Economy::build(scenario, x_min, x_ag, seed, false)
    }

    /// Like `new`, with the fractions swapped in the first exchange of each pair (`x_min`) and in each purchase
    /// (`x_ag`). With `trace` it records what `viewer/index.html` shows; see `finish_trace`.
    pub fn with_slices(scenario: Scenario, x_min: f64, x_ag: f64, seed: u64, trace: bool) -> Economy {
        Economy::build(scenario, x_min, x_ag, seed, trace)
    }

    /// Simulates `days` days and measures them as one window. Wages, remittances and transfers are paid every 30 days,
    /// starting on day 1. `Scenario::days` is not a limit.
    ///
    /// # Panics
    /// If `days` is 0.
    pub fn advance(&mut self, days: usize) -> Snapshot {
        assert!(days > 0, "a window needs at least one day");
        for _ in 0..days {
            self.step();
        }
        self.measure()
    }

    /// `advance(30)`.
    pub fn advance_month(&mut self) -> Snapshot {
        self.advance(30)
    }

    /// Fraction (0 to 1) that each side swaps in every purchase from now on.
    pub fn set_slice(&mut self, x: f64) {
        self.x_ag = to_x(x);
    }

    pub fn slice(&self) -> f64 {
        self.x_ag as f64 / X_SCALE as f64
    }

    /// Fraction (0 to 1) that each side swaps, at least, the first time two accounts trade from now on.
    pub fn set_first_slice(&mut self, x: f64) {
        self.s.params.x_min = to_x(x);
    }

    pub fn first_slice(&self) -> f64 {
        self.s.params.x_min as f64 / X_SCALE as f64
    }

    /// Lowers to `fraction` the reserve of every account that has a higher one. The rules do not allow raising it
    /// (§3.4): to start with a higher reserve, set `Scenario::dl.reserve`.
    pub fn lower_reserve(&mut self, fraction: f64) {
        let new = to_x(fraction);
        for id in 0..self.s.len() as AccountId {
            if self.s.holding(id, id).r > new {
                self.s.lower_reserve(id, new).expect("lower than the current reserve");
            }
        }
    }

    /// Whether the government pays and buys through DL from now on. In a scenario with `[adopt]` it can still join by
    /// itself later.
    pub fn set_government(&mut self, uses_dl: bool) {
        self.on[self.gov as usize] = uses_dl;
    }

    /// Days simulated so far.
    pub fn day(&self) -> usize {
        self.day
    }

    pub fn scenario(&self) -> &Scenario {
        &self.sc
    }

    pub fn adults(&self) -> &[Adult] {
        &self.adults
    }

    pub fn firms(&self) -> &[Biz] {
        &self.biz
    }

    /// Adults of each household, as indices in `adults`.
    pub fn households(&self) -> &[Vec<usize>] {
        &self.hh_adults
    }

    pub fn government(&self) -> AccountId {
        self.gov
    }

    pub fn uses_dl(&self, id: AccountId) -> bool {
        self.on.get(id as usize).copied().unwrap_or(false)
    }

    /// Who owns what: `ledger().holding(a, b).w` is what `a` owns of `b`, out of `dl_core::U`.
    pub fn ledger(&self) -> &State {
        &self.s
    }

    /// The trace for the viewer in JSON, if it was asked for.
    pub fn finish_trace(self) -> Option<String> {
        self.tr.map(Tracer::finish)
    }

    fn build(scenario: Scenario, x_min: f64, x_ag: f64, seed: u64, trace: bool) -> Economy {
        let sc = &scenario;
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut s = State::new(Params { x_min: to_x(x_min), dust_min: sc.dl.dust_min, min_per_relation: true, reserve_max: U / 2 });
        s.own_only = sc.dl.own_only;
        let x_ag = to_x(x_ag);
        // Accounts: 0 genesis, 1 government, 2..=6 external income sources, then one external supplier per sector. All
        // except genesis and the Sybils are born with the reserve of `dl.reserve` (§3.4).
        let res_u = (sc.dl.reserve * U as f64).round() as i64;
        let mk = |s: &mut State| s.create_account_with_reserve(res_u).expect("reserve within ρ_max");
        let gov = mk(&mut s);
        let fishing = mk(&mut s);
        let dottv = mk(&mut s);
        let trust = mk(&mut s);
        let donors = mk(&mut s);
        let diaspora = mk(&mut s);
        let suppliers: Vec<AccountId> = sc.kinds.iter().map(|_| mk(&mut s)).collect();
        let n_ext = 5 + suppliers.len();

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
        ex(&mut s, GENESIS, gov, 0);
        for k in 0..by_kind.len() {
            if let Some(&b) = by_kind[k].first() {
                ex(&mut s, GENESIS, biz[b].id, 0);
            }
        }
        for k in 0..5.min(adults.len()) {
            ex(&mut s, GENESIS, adults[k * 97 % adults.len()].id, 0);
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
                theta_a[i] = (ad.theta_min + rng.random::<f64>() * (ad.theta_max - ad.theta_min) + ad.rich_resist * (r as f64 / n - 0.5))
                    .clamp(0.0, 1.0);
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
        let spend_dl = vec![0.0f64; adults.len()];
        let spend_all = vec![0.0f64; adults.len()];
        let sales_dl = vec![0.0f64; biz.len()];
        let sales_all = vec![0.0f64; biz.len()];
        let wage_out = vec![0.0f64; adults.len()]; // wage that entered the distribution address in the window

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
        let profit = vec![0.0f64; n0]; // declared profit per account (enters the cascade)
        let profit_ema = vec![0.0f64; n0]; // AUD/year, to value units in the fine
        let base_extra = vec![0.0f64; adults.len()]; // profit that without DL goes to the owner
        let dl_extra = vec![0.0f64; adults.len()]; // evaded profit: goes straight to the owner with DL too
        let biz_profit = vec![0.0f64; biz.len()]; // profit in the window per private firm (counterfactual of sharing with employees)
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
        let tr: Option<Tracer> = trace.then(|| {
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
        Economy {
            rng,
            s,
            sc: scenario,
            x_ag,
            gov,
            fishing,
            dottv,
            trust,
            donors,
            diaspora,
            suppliers,
            n_ext,
            hh_size,
            hh_adults,
            adults,
            biz,
            by_kind,
            pop_cum,
            remit,
            transfer,
            subsist,
            on,
            theta_a,
            theta_b,
            eligible,
            spend_dl,
            spend_all,
            sales_dl,
            sales_all,
            wage_out,
            budget,
            spend_cum,
            profit,
            profit_ema,
            base_extra,
            dl_extra,
            biz_profit,
            staff,
            tr,
            vol_dl: 0.0,
            vol_all: 0.0,
            soe_base: 0.0,
            soe_direct: 0.0,
            fines: 0.0,
            gain: 0.0,
            sybils: Vec::new(),
            attacker: None,
            day: 0,
            window_start: 1,
        }
    }

    /// One day: monthly payments, purchases, imports, profit and adoption decisions.
    fn step(&mut self) {
        self.day += 1;
        let &mut Economy {
            ref mut rng,
            ref mut s,
            ref sc,
            x_ag,
            gov,
            fishing,
            dottv,
            trust,
            donors,
            diaspora,
            ref suppliers,
            ref hh_adults,
            ref adults,
            ref biz,
            ref by_kind,
            ref pop_cum,
            ref remit,
            transfer,
            ref mut on,
            ref theta_a,
            ref theta_b,
            ref eligible,
            ref mut spend_dl,
            ref mut spend_all,
            ref mut sales_dl,
            ref mut sales_all,
            ref mut wage_out,
            ref budget,
            ref spend_cum,
            ref mut profit,
            ref mut profit_ema,
            ref mut base_extra,
            ref mut dl_extra,
            ref mut biz_profit,
            ref staff,
            ref mut tr,
            ref mut vol_dl,
            ref mut vol_all,
            ref mut soe_base,
            ref mut soe_direct,
            ref mut fines,
            ref mut gain,
            ref mut sybils,
            ref mut attacker,
            day,
            ..
        } = self;
        // Monthly payments: wages, external income of the government, remittances and transfers.
        if day % 30 == 1 {
            for a in adults {
                if let Some(e) = a.employer
                    && on[e as usize]
                    && on[a.id as usize]
                {
                    ex(s, e, a.id, 0);
                }
            }
            if on[gov as usize] {
                for e in [fishing, dottv, trust, donors] {
                    ex(s, e, gov, 0);
                }
            }
            for (h, members) in hh_adults.iter().enumerate() {
                let head = adults[members[0]].id;
                if remit[h] > 0.0 && on[head as usize] {
                    ex(s, diaspora, head, 0);
                }
                if transfer > 0.0 && on[head as usize] && on[gov as usize] {
                    ex(s, gov, head, 0);
                }
            }
        }
        // Sybil attack (§3.3): one adult creates accounts that only endorse each other.
        if sc.attack.sybils > 0 && day == sc.attack.sybil_day.max(1) {
            let a = rng.random_range(0..adults.len());
            *attacker = Some(a);
            for _ in 0..sc.attack.sybils {
                let y = s.create_account();
                on.push(true);
                ex(s, adults[a].id, y, 0);
                sybils.push(y);
            }
        }
        for k in 0..sybils.len() {
            let j = sybils[rng.random_range(0..sybils.len())];
            if j != sybils[k] {
                ex(s, sybils[k], j, to_x(0.05));
            }
        }
        profit.resize(s.len(), 0.0);
        profit_ema.resize(s.len(), 0.0);

        // Household purchases.
        let mut sales = vec![0.0f64; biz.len()];
        let mut sales_n = vec![0u32; biz.len()];
        for (ai, a) in adults.iter().enumerate() {
            let c = poisson(rng, sc.hh.purchases_per_adult_day);
            if c == 0 || budget[ai] <= 0.0 {
                continue;
            }
            let amt = budget[ai] / sc.hh.purchases_per_adult_day;
            let a_on = on[a.id as usize];
            for _ in 0..c {
                let k = pick(spend_cum, rng.random());
                let b = choose(rng, &by_kind[k], &pop_cum[k], biz, on, a_on, &sc.adopt);
                sales[b] += amt;
                sales_n[b] += 1;
                let b_on = on[biz[b].id as usize];
                spend_all[ai] += amt;
                sales_all[b] += amt;
                *vol_all += amt;
                if b_on {
                    spend_dl[ai] += amt;
                }
                if a_on {
                    sales_dl[b] += amt;
                }
                let new = tr.is_some() && a_on && b_on && !s.relations.contains_key(&(a.id.min(biz[b].id), a.id.max(biz[b].id)));
                if a_on && b_on {
                    *vol_dl += amt;
                    ex(s, a.id, biz[b].id, x_ag);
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
                    let b = choose(rng, &by_kind[k], &pop_cum[k], biz, on, g_on, &sc.adopt);
                    sales[b] += amt;
                    sales_n[b] += 1;
                    sales_all[b] += amt;
                    *vol_all += amt;
                    if g_on {
                        sales_dl[b] += amt;
                    }
                    let dl = g_on && on[biz[b].id as usize];
                    let new = tr.is_some() && dl && !s.relations.contains_key(&(gov.min(biz[b].id), gov.max(biz[b].id)));
                    if dl {
                        *vol_dl += amt;
                        ex(s, gov, biz[b].id, x_ag);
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
                    ex(s, b.id, suppliers[b.kind], x_ag);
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
                *soe_base += p;
                *soe_direct += evaded + normal;
            }
            if let Some(t) = tr.as_mut() {
                let oc = b.owner.map_or(t.g, |o| t.cls_of(adults[o].id));
                t.biz_day(bi, b.kind, sales[bi], imports, p, evaded, normal, b_on, oc);
            }
            // Reports (§8c.3–§8c.5): fine = M · evaded · fraction reported · (1 − self-ownership).
            if b_on && evaded > 0.0 {
                let selfw = s.holding(b.id, b.id).w as f64 / U as f64;
                *gain += evaded * (1.0 - selfw);
                let n_ev = sales_n[bi] as f64 * b.evade;
                let reported = (0..n_ev.round() as usize).filter(|_| rng.random::<f64>() < sc.attack.report).count() as f64;
                if reported > 0.0 {
                    let fine = sc.attack.fine_m * evaded * (reported / n_ev.max(1.0)) * (1.0 - selfw);
                    let reporter = adults[rng.random_range(0..adults.len())].id;
                    let ema = &profit_ema;
                    // Price in µAUD per unit: annual profit of the account divided into U units.
                    let price = |j: AccountId| (ema.get(j as usize).copied().unwrap_or(0.0) * 1e6 / U as f64) as u128;
                    if let Ok(out) = s.collect_fine(b.id, reporter, (fine * 1e6) as u128, price) {
                        *fines += out.collected as f64 / 1e6;
                        if let Some(t) = tr.as_mut() {
                            t.fine(day, b.id, reporter, out.collected as f64 / 1e6);
                        }
                    }
                }
            }
        }

        // Adoption decisions: each account looks at how much of its network already uses DL; with `exit` > 0 it can
        // also leave.
        if let Some(ad) = sc.adopt.as_ref().filter(|ad| day % ad.every == 0) {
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
                } else if net_b[bi] >= theta_b[bi]
                    || (eligible[id] && rng.random::<f64>() < sp)
                    || (shock && rng.random::<f64>() < ad.shock_biz)
                {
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
                } else if by_payroll
                    || bought >= theta_a[ai]
                    || (eligible[id] && rng.random::<f64>() < sp)
                    || (shock && rng.random::<f64>() < ad.shock_adults)
                {
                    on[id] = true;
                }
            }
            spend_dl.iter_mut().for_each(|x| *x = 0.0);
            spend_all.iter_mut().for_each(|x| *x = 0.0);
            sales_dl.iter_mut().for_each(|x| *x = 0.0);
            sales_all.iter_mut().for_each(|x| *x = 0.0);
        }
    }

    /// Closes the window: distributes the declared profit of the days since the last measurement and compares incomes.
    fn measure(&mut self) -> Snapshot {
        let &mut Economy {
            fishing,
            n_ext,
            ref s,
            ref sc,
            gov,
            ref hh_size,
            ref hh_adults,
            ref adults,
            ref biz,
            ref remit,
            transfer,
            ref subsist,
            ref on,
            ref mut wage_out,
            ref budget,
            ref mut profit,
            ref mut base_extra,
            ref mut dl_extra,
            ref mut biz_profit,
            ref staff,
            ref mut tr,
            ref mut vol_dl,
            ref mut vol_all,
            ref mut soe_base,
            ref mut soe_direct,
            fines,
            gain,
            ref sybils,
            attacker,
            day,
            ref mut window_start,
            ..
        } = self;
        let n_hh = hh_adults.len();
        let is_ext = |i: AccountId| (fishing..fishing + n_ext as AccountId).contains(&i);
        let span = (day + 1 - *window_start) as f64;
        let annual = 365.0 / span;
        // Aggregate cascade (§8b.2): linear, so distributing the sum is equivalent to distributing each income.
        let od = tr.as_ref().map(|t| cascade_od(s, profit, &t.src_of(s.len()), t.ns, sc.dl.max_hops));
        let kept = match (&od, &tr) {
            (Some(od), Some(t)) => od.chunks(t.ns).map(|c| c.iter().sum()).collect(),
            _ => {
                // When `people_keep` is set, non-firm accounts keep incoming payouts instead of cascading them on.
                let mut stops = vec![sc.dl.people_keep; s.len()];
                biz.iter().for_each(|b| stops[b.id as usize] = false);
                cascade_all(s, profit, sc.dl.max_hops, &stops)
            }
        };
        // Self-ownership of the firm: with `self_to_owner` it belongs to the owner (or to the government if
        // public).
        let mut own_self = vec![0.0f64; adults.len()];
        let mut gov_self = 0.0f64;
        if sc.dl.self_to_owner {
            for b in biz {
                match b.owner {
                    Some(o) => own_self[o] += kept[b.id as usize],
                    None => gov_self += kept[b.id as usize],
                }
            }
        }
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
            (0..n_hh).map(|h| (hh_adults[h].iter().map(|&i| inc[i]).sum::<f64>() + remit[h] + transfer + subsist[h]) / hh_size[h]).collect()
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
        c_coop.iter_mut().zip(budget).for_each(|(x, b)| *x += m * b / bsum);
        let pcs: Vec<Vec<f64>> = [&c_div, &c_tax, &c_share, &c_coop].iter().map(|v| pc(v)).collect();
        let pov = 0.5 * mb; // fixed relative poverty line: 50% of the median without DL
        let ad_a = adults.iter().filter(|a| on[a.id as usize]).count() as f64 / adults.len() as f64;
        let ad_b = biz.iter().filter(|b| on[b.id as usize]).count() as f64 / biz.len() as f64;
        let vol = *vol_dl / vol_all.max(1e-9);
        let biz_ids: Vec<AccountId> = biz.iter().map(|b| b.id).collect();
        let part =
            adults.iter().filter(|a| biz_ids.iter().any(|&j| s.holding(a.id, j).w * 10_000 >= U)).count() as f64 / adults.len() as f64;
        let selfs: Vec<f64> = biz.iter().map(|b| s.holding(b.id, b.id).w as f64 / U as f64).collect();
        let r = reputation(s);
        let rt: f64 = r.iter().map(|&x| x as f64).sum::<f64>().max(1.0);
        let mut rs: Vec<f64> = r.iter().map(|&x| x as f64 / rt).collect();
        let gen_share = rs[GENESIS as usize];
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
        let cons = s.check_invariants().is_ok();
        let nnz = s.nnz();
        if let Some(t) = tr.as_mut() {
            t.frame(FrameIn {
                day,
                annual,
                s,
                kept: &kept,
                od: od.as_deref().unwrap_or(&[]),
                adults,
                biz,
                hh_adults,
                hh_size,
                on,
                base_extra,
                dl_extra,
                own_self: &own_self,
                gov_self,
                soe_base: *soe_base,
                soe_direct: *soe_direct,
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
        (*soe_base, *soe_direct) = (0.0, 0.0);
        let snapshot = Snapshot {
            day,
            conserved: cons,
            without_dl: metrics(&pb, pov),
            with_dl: metrics(&pd, pov),
            median_without_dl: mb,
            median_with_dl: md,
            participation: part,
            self_ownership: median(&selfs),
            reputation: Reputation {
                top10: top,
                genesis: gen_share,
                sybils: syb,
                adults: rep_p,
                firms: rep_b,
                government: rep_g,
                external: rep_e,
            },
            fines_over_gain: eva,
            leak,
            government_share: gov_kept,
            entries: nnz,
            accounts: s.len(),
            moved: m,
            adults_using: ad_a,
            firms_using: ad_b,
            government_uses: on[gov as usize],
            volume_share: vol,
            counterfactuals: Counterfactuals {
                dividend: metrics(&pcs[0], pov),
                tax: metrics(&pcs[1], pov),
                profit_sharing: metrics(&pcs[2], pov),
                cooperative: metrics(&pcs[3], pov),
            },
            income_without_dl: pb,
            income_with_dl: pd,
        };
        profit.iter_mut().for_each(|p| *p = 0.0);
        base_extra.iter_mut().for_each(|p| *p = 0.0);
        dl_extra.iter_mut().for_each(|p| *p = 0.0);
        biz_profit.iter_mut().for_each(|p| *p = 0.0);
        wage_out.iter_mut().for_each(|p| *p = 0.0);
        (*vol_dl, *vol_all) = (0.0, 0.0);
        *window_start = day + 1;
        snapshot
    }
}

/// Swaps the same fraction `x` both ways.
fn ex(s: &mut State, a: AccountId, b: AccountId, x: i64) {
    s.exchange(a, b, x, x).expect("valid exchange");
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

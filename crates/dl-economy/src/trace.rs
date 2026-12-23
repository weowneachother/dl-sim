//! Classes: D1..D10 (households by decile of per capita income without profits, fixed at the start), one sector per
//! `kind`, G (government), X (external sector: income and suppliers) and O (genesis and Sybils). Sources of the
//! cascade: each sector, X (margin of suppliers), G, P (wages with `wage_dist`) and O. Amounts are for the window
//! unless marked annual.

use std::{collections::HashMap, fmt::Write as _};

use dl_core::{AccountId, State, U};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::{
    economy::{Adult, Biz},
    scenario::Scenario,
    stats::{gini, median},
};

pub(crate) struct TraceSetup<'a> {
    pub(crate) sc: &'a Scenario,
    pub(crate) x_min: f64,
    pub(crate) x_ag: f64,
    pub(crate) seed: u64,
    pub(crate) gov: AccountId,
    pub(crate) ext0: AccountId,
    pub(crate) n_ext: usize,
    pub(crate) adults: &'a [Adult],
    pub(crate) biz: &'a [Biz],
    pub(crate) hh_adults: &'a [Vec<usize>],
    pub(crate) hh_size: &'a [f64],
    pub(crate) remit: &'a [f64],
    pub(crate) transfer: f64,
    pub(crate) subsist: &'a [f64],
    pub(crate) pop_cum: &'a [Vec<f64>],
    pub(crate) by_kind: &'a [Vec<usize>],
    pub(crate) staff: &'a [Vec<usize>],
    pub(crate) n_acc: usize,
}

pub(crate) struct FrameIn<'a> {
    pub(crate) day: usize,
    pub(crate) annual: f64,
    pub(crate) s: &'a State,
    pub(crate) kept: &'a [f64],
    pub(crate) od: &'a [f64],
    pub(crate) adults: &'a [Adult],
    pub(crate) biz: &'a [Biz],
    pub(crate) hh_adults: &'a [Vec<usize>],
    pub(crate) hh_size: &'a [f64],
    pub(crate) on: &'a [bool],
    pub(crate) base_extra: &'a [f64],
    pub(crate) dl_extra: &'a [f64],
    pub(crate) own_self: &'a [f64],
    pub(crate) gov_self: f64,
    pub(crate) soe_base: f64,
    pub(crate) soe_direct: f64,
    pub(crate) pb: &'a [f64],
    pub(crate) pd: &'a [f64],
    pub(crate) mb: f64,
    pub(crate) gini_b: f64,
    pub(crate) gini_d: f64,
    pub(crate) leak: f64,
    pub(crate) rep: [f64; 6],
    pub(crate) eva: f64,
    pub(crate) cf: [f64; 4],
}

struct Follow {
    role: &'static str,
    acc: AccountId,
    buys: u32,
    sells: u32,
    new_rel: u32,
    fines: f64,
}

pub(crate) struct Tracer {
    k: usize,
    c: usize,
    pub(crate) g: usize,
    pub(crate) ns: usize,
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
    pub(crate) fn new(t: TraceSetup) -> Tracer {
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
            .map(|h| {
                (t.hh_adults[h].iter().map(|&i| t.adults[i].wage).sum::<f64>() + t.remit[h] + t.transfer + t.subsist[h]) / t.hh_size[h]
            })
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
        if let Some(i) = (0..na).find(|&i| t.adults[i].employer.is_none() && hh_dec[t.adults[i].hh] == 0 && t.remit[t.adults[i].hh] == 0.0)
        {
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
        let follow_js =
            tr.follow.iter().map(|f| format!("{{\"role\":\"{}\",\"ref\":\"{}\"}}", f.role, tr.rf(f.acc))).collect::<Vec<_>>().join(",");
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

    pub(crate) fn cls_of(&self, id: AccountId) -> usize {
        self.cls.get(id as usize).map_or(self.c - 1, |&c| c as usize)
    }
    fn dest_of(&self, id: AccountId) -> usize {
        self.dest.get(id as usize).map_or(self.c - 1, |&c| c as usize)
    }
    pub(crate) fn src_of(&self, n: usize) -> Vec<u8> {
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
    pub(crate) fn buy(&mut self, day: usize, a: AccountId, b: AccountId, k: usize, amt: f64, dl: bool, new: bool) {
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
    pub(crate) fn biz_day(&mut self, bi: usize, k: usize, sales: f64, imports: f64, p: f64, evaded: f64, normal: f64, on: bool, oc: usize) {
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

    pub(crate) fn fine(&mut self, day: usize, b: AccountId, reporter: AccountId, amt: f64) {
        self.fines_w += amt;
        if let Some(&f) = self.follow_ix.get(&b) {
            self.follow[f].fines += amt;
        }
        if self.fev.len() < 20 {
            self.fev.push(format!("[{day},\"{}\",\"{}\",{}]", self.rf(b), self.rf(reporter), jn(amt)));
        }
    }

    pub(crate) fn frame(&mut self, f: FrameIn) {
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
                    } else if self.self_to_owner
                        && let Some(o) = f.biz[bj].owner
                    {
                        stake_d[o] += h.w as f64 / u * self.ema[bj];
                    }
                }
                if j as usize != i
                    && let Some(&fx) = self.follow_ix.get(&j)
                {
                    owners_of[fx].push((i as AccountId, h.w));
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
            let top = |v: &[(AccountId, i64)]| {
                v.iter().take(6).map(|&(j, w)| format!("[\"{}\",{}]", self.rf(j), jn(w as f64 / u))).collect::<Vec<_>>().join(",")
            };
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
                let _ = write!(
                    extra,
                    ",\"sales\":{},\"p\":{},\"decl\":{},\"ev\":{},\"hold_n\":{}",
                    jn(w[0] * an),
                    jn(w[1] * an),
                    jn(w[2] * an),
                    jn(w[3] * an),
                    holders[bi]
                );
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
        if self.frames.len().is_multiple_of(4) {
            let ownpc: Vec<f64> =
                (0..n_hh).map(|h| (f.hh_adults[h].iter().map(|&i| own_d[i]).sum::<f64>() / f.hh_size[h]).round()).collect();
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
                    if j != a
                        && h.w * 1000 >= U
                        && let Some(&sj) = self.sample_ix.get(&j)
                    {
                        edges.push(format!("[{si},{sj},{}]", jn(h.w as f64 / u)));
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

    pub(crate) fn finish(self) -> String {
        format!(
            "{{\"meta\":{},\n\"frames\":[{}],\n\"hh\":[{}],\n\"graphs\":[{}]}}\n",
            self.meta,
            self.frames.join(",\n"),
            self.hh_frames.join(",\n"),
            self.graphs.join(",\n")
        )
    }
}

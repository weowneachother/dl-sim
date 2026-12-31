//! The scenario file: every parameter of the economy, with its default.

use dl_core::X_SCALE;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Scenario {
    pub name: String,
    pub seed: u64,
    pub days: usize,
    pub sample_every: usize,
    pub pop: Pop,
    pub ext: External,
    pub gov: Gov,
    pub hh: Households,
    pub kinds: Vec<Kind>,
    pub dl: Dl,
    #[serde(default)]
    pub attack: Attack,
    /// Endogenous adoption (Granovetter on the network of purchases and employment). Without this section, everyone
    /// uses DL from day 1.
    pub adopt: Option<Adopt>,
    pub sweep: Sweep,
}

impl Scenario {
    /// Reads a scenario in TOML and applies `pop.scale` to households, jobs, firms and aggregate amounts.
    pub fn from_toml(text: &str) -> Result<Scenario, toml::de::Error> {
        let mut sc: Scenario = toml::from_str(text)?;
        let k = sc.pop.scale;
        if k != 1.0 {
            let n = |x: usize| ((x as f64 * k).round() as usize).max(1);
            sc.pop.households = n(sc.pop.households);
            sc.gov.employees = n(sc.gov.employees);
            for m in [
                &mut sc.ext.fishing,
                &mut sc.ext.dottv,
                &mut sc.ext.trust_fund,
                &mut sc.ext.grants,
                &mut sc.ext.remittances,
                &mut sc.gov.transfers,
                &mut sc.gov.purchases,
            ] {
                *m *= k;
            }
            for kd in &mut sc.kinds {
                kd.count = n(kd.count);
                kd.employees = n(kd.employees);
            }
        }
        Ok(sc)
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Adopt {
    /// Initial fraction of adults and of firms that use DL.
    pub p0: f64,
    #[serde(default)]
    pub biz0: f64,
    /// The government uses DL from the start (pays wages and buys through DL).
    #[serde(default)]
    pub gov: bool,
    /// If it does not start out adopted, the government adopts when this fraction of adults already uses DL.
    #[serde(default = "half")]
    pub gov_theta: f64,
    /// A buyer with DL chooses a firm with DL `pref` times more than one without DL.
    #[serde(default = "one")]
    pub pref: f64,
    /// Threshold of each account ~ U(theta_min, theta_max): it adopts when that fraction of its network (purchases,
    /// sales or employees) uses DL.
    #[serde(default = "half")]
    pub theta_max: f64,
    /// Floor of the threshold: the threshold is U(theta_min, theta_max). With floor 0 there is always someone who
    /// adopts with almost nothing.
    #[serde(default)]
    pub theta_min: f64,
    /// Shift of the threshold by income rank: the richest adult adds `rich_resist/2`, the poorest subtracts it.
    #[serde(default)]
    pub rich_resist: f64,
    /// If the employer uses DL, the wage arrives at the employee's distribution address: they adopt without deciding.
    #[serde(default = "yes")]
    pub payroll_norm: bool,
    /// How often, in days, decisions are reviewed.
    #[serde(default = "thirty")]
    pub every: usize,
    /// Spontaneous adoption (Bass innovation): annual probability that an account without DL adopts on its own.
    #[serde(default)]
    pub spont: f64,
    /// Bass imitation: the annual probability of adopting spontaneously rises by `imitate × fraction of adults with
    /// DL`.
    #[serde(default)]
    pub imitate: f64,
    /// Bass potential market: only this fraction of accounts adopts by innovation or imitation; the rest, only
    /// through their network.
    #[serde(default = "one")]
    pub market: f64,
    /// Exit with hysteresis: whoever uses DL leaves it if the fraction of their network with DL falls below `exit *
    /// threshold`. 0 = never leaves.
    #[serde(default)]
    pub exit: f64,
    /// Policy event (El Salvador 2021 type): on that day the government adopts and a push of adults and firms enters.
    #[serde(default)]
    pub shock_day: Option<usize>,
    #[serde(default)]
    pub shock_adults: f64,
    #[serde(default)]
    pub shock_biz: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Pop {
    pub households: usize,
    pub household_size_mean: f64,
    /// Scales everything (households, jobs, firms and aggregate amounts) for small tests with the same structure.
    #[serde(default = "one")]
    pub scale: f64,
    /// Fraction of each household aged 15 or over: each adult is an account.
    pub adults_share: f64,
}

/// Income entering from outside, in AUD per year. The government's items are used for calibration, not for the
/// distribution.
#[derive(Deserialize, Clone, Debug)]
pub struct External {
    pub fishing: f64,
    pub dottv: f64,
    pub trust_fund: f64,
    pub grants: f64,
    pub remittances: f64,
    pub remittance_household_share: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Gov {
    pub employees: usize,
    pub wage_mean: f64,
    #[serde(default = "sigma_wage")]
    pub wage_sigma: f64,
    /// Transfers to households (pensions, scholarships), AUD/year, distributed per household.
    pub transfers: f64,
    /// Government purchases from local firms, AUD/year, according to `Kind::gov_share`.
    pub purchases: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Households {
    /// Fraction of monetary income that is spent at local firms.
    pub consume_rate: f64,
    pub purchases_per_adult_day: f64,
    /// Own production (fishing, pulaka), AUD per person per year. It does not go through DL; it counts equally in
    /// both incomes.
    pub subsistence_per_capita: f64,
    /// Imputed rent of owner-occupied housing, AUD per person per year (HIES: ~14% of income). Equal in both incomes.
    #[serde(default)]
    pub imputed_rent_per_capita: f64,
    /// The owners of private firms come from the richest `owner_pool` of adults.
    pub owner_pool: f64,
    /// Fraction of the wage that each person routes into their distribution address (§8b.1): it is distributed by
    /// `W[·][a]` just like the profit of a firm. 0 = only firms distribute.
    #[serde(default)]
    pub wage_dist: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Kind {
    pub kind: String,
    pub count: usize,
    #[serde(default)]
    pub public: bool,
    pub employees: usize,
    pub wage_mean: f64,
    /// Share of household spending.
    pub spend_share: f64,
    #[serde(default)]
    pub gov_share: f64,
    /// Declared profit over sales (§8b.1).
    pub margin: f64,
    /// Fraction of sales that is paid to suppliers abroad.
    pub import_share: f64,
    #[serde(default = "one")]
    pub popularity_sigma: f64,
    #[serde(default = "sigma_wage")]
    pub wage_sigma: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Dl {
    pub dust_min: i64,
    /// Margin that external suppliers declare on what they sell in the country.
    pub ext_margin: f64,
    #[serde(default = "max_hops")]
    pub max_hops: usize,
    /// Self-ownership reserve (fraction of U) with which local and external accounts are created (§3.4; Q27 approved:
    /// 0.5 by default in the wallet, the same for people and businesses). 0 = no reserve.
    #[serde(default)]
    pub reserve: f64,
    /// Normal return r of Q27 (§8b.1): declared profit = profit − r·K; r·K stays entirely with the owner. 0 = the
    /// accounting profit is declared.
    #[serde(default)]
    pub rk: f64,
    /// K / annual sales of each firm, for r·K. [EST] The model does not model capital.
    #[serde(default = "capital_sales")]
    pub capital_sales: f64,
    /// What the cascade leaves in a firm's account (its self-ownership, ≥ the reserve) belongs to the owner, or to
    /// the government if the company is public. Without this it is lost (before, ~3.5% of what was declared; with a
    /// 50% reserve it is ≥ half).
    #[serde(default)]
    pub self_to_owner: bool,
    /// Ablation switch: when true, accounts trade only their own self-ownership and keep received shares in others.
    #[serde(default)]
    pub own_only: bool,
    /// Ablation switch: when true, payouts reaching people, the government, or external accounts stop there instead
    /// of cascading further (firms still distribute incoming payouts to their owners).
    #[serde(default)]
    pub people_keep: bool,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Attack {
    #[serde(default)]
    pub sybils: usize,
    #[serde(default)]
    pub sybil_day: usize,
    /// Fraction of private firms that evade `evade` of their profit.
    #[serde(default)]
    pub evaders: f64,
    #[serde(default)]
    pub evade: f64,
    /// Probability that an evaded sale is reported (§8c.3).
    #[serde(default)]
    pub report: f64,
    #[serde(default = "ten")]
    pub fine_m: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Sweep {
    pub x_min: Vec<f64>,
    pub x_ag: Vec<f64>,
    /// Extra seeds (paired: the same seed gives the same economy in each variant). Empty = only `seed`.
    #[serde(default)]
    pub seeds: Vec<u64>,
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

pub(crate) fn to_x(f: f64) -> i64 {
    ((f * X_SCALE as f64).round() as i64).clamp(0, X_SCALE)
}

//! Full economy (SIM_ECONOMIA.md): households, firms by sector, government and external sector, calibrated with real
//! data (E1–E4). Each payment is an `EXCHANGE`; declared profit is distributed in a cascade (§8b.2) and compared
//! against the same economy without DL (all the profit goes to the owner).
//!
//! Usage: `economia scenarios/tuvalu.toml [--trace]` → `runs/<name>/xmin<X>_xag<Y>.json` (series of indicators) and
//! `.csv`. With `--trace` it also writes `<file>.trace.json`: a compact trace for the viewer `viewer/index.html` with
//! flows aggregated by class (households by decile, firms by sector, government, external sector), aggregate
//! ownership, a sample of events, named accounts that are followed, and snapshots of the aggregate `W` graph (see
//! `trace.rs` in `dl-economy`, where the model lives).

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use dl_economy::{Economy, Metrics, Scenario};

const HELP: &str = r#"economia — full economy: households, firms by sector, government and external sector

Usage: economia <scenario.toml> [--trace]

Arguments:
  <scenario.toml>  Path to the TOML scenario file.

Writes:
  runs/<name>/xmin<X>_xag<Y>.json
  runs/<name>/xmin<X>_xag<Y>.csv
  With --trace, also <file>.trace.json next to each JSON output.

Options:
  --trace     Also write a compact trace (<file>.trace.json) for the viewer.
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.iter().find(|a| !a.starts_with("--")).cloned() else {
        eprintln!("error: missing scenario file\n\n{HELP}");
        std::process::exit(2);
    };
    let trace = args.iter().any(|a| a == "--trace");
    let text = dl_sim::scenario_or_exit(dl_sim::read_scenario(&path));
    let sc = dl_sim::scenario_or_exit(
        Scenario::from_toml(&text)
            .map_err(|err| format!("invalid TOML in scenario '{path}': {err}")),
    );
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

fn run(sc: &Scenario, x_min: f64, x_ag: f64, seed: u64, file: &Path, trace: bool) {
    let mut e = Economy::with_slices(sc.clone(), x_min, x_ag, seed, trace);
    let mut series = String::new();
    let mut csv = String::from("day,cons,gini,med,part,self,top,gen,syb,eva,gini_base,gini_dl,med_base,med_dl,leak,gov_kept,nnz,entries_mean,secs,gini_div,gini_tax,gini_share,gini_coop,moved\n");
    let t0 = Instant::now();
    while e.day() < sc.days {
        // Up to the next multiple of `sample_every`, or the last day.
        let n = e.advance((sc.sample_every - e.day() % sc.sample_every).min(sc.days - e.day()));
        let secs = t0.elapsed().as_secs_f64();
        let (b, d, cf, rep) = (&n.without_dl, &n.with_dl, &n.counterfactuals, &n.reputation);
        let (day, nnz, part, leak, gov_kept, m) = (n.day, n.entries, n.participation, n.leak, n.government_share, n.moved);
        let cons = if n.conserved { 0.0 } else { 1.0 };
        let (gb, gd, mb, md) = (b.gini, d.gini, n.median_without_dl, n.median_with_dl);
        let (top, gen_share, rep_p, rep_b, rep_g, rep_e) = (rep.top10, rep.genesis, rep.adults, rep.firms, rep.government, rep.external);
        let (ad_a, ad_b, ad_g, vol) = (n.adults_using, n.firms_using, n.government_uses as u8, n.volume_share);
        let row = format!(
            "{{\"day\":{day},\"cons\":{cons},\"gini\":{:.6},\"med\":{:.6},\"part\":{part:.6},\"self\":{:.6},\"top\":{top:.6},\"gen\":{gen_share:.6},\"syb\":{},\"eva\":{},\"gini_base\":{gb:.6},\"gini_dl\":{gd:.6},\"med_base\":{mb:.2},\"med_dl\":{md:.2},\"leak\":{leak:.6},\"gov_kept\":{gov_kept:.6},\"nnz\":{nnz},\"entries_mean\":{:.2},\"secs\":{secs:.1},\"rep_persons\":{rep_p:.6},\"rep_biz\":{rep_b:.6},\"rep_gov\":{rep_g:.6},\"rep_ext\":{rep_e:.6},\"moved\":{m:.0},\"adopt_adults\":{ad_a:.4},\"adopt_biz\":{ad_b:.4},\"adopt_gov\":{ad_g},\"dl_volume\":{vol:.4},\"base\":{},\"dl\":{},\"cf_div\":{},\"cf_tax\":{},\"cf_share\":{},\"cf_coop\":{}}}",
            gb - gd,
            md / mb - 1.0,
            n.self_ownership,
            opt(rep.sybils),
            opt(n.fines_over_gain),
            nnz as f64 / n.accounts as f64,
            metrics(b),
            metrics(d),
            metrics(&cf.dividend),
            metrics(&cf.tax),
            metrics(&cf.profit_sharing),
            metrics(&cf.cooperative)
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
            n.self_ownership,
            opt(rep.sybils),
            opt(n.fines_over_gain),
            nnz as f64 / n.accounts as f64,
            cf.dividend.gini,
            cf.tax.gini,
            cf.profit_sharing.gini,
            cf.cooperative.gini
        );
        eprintln!("{}: day {day}, nnz {nnz}, {secs:.0}s", file.display());
    }
    let json = format!(
        "{{\"name\":\"{}\",\"variant\":\"xmin{x_min}_xag{}_s{seed}\",\"params\":{{\"seed\":{seed},\"x_min\":{x_min},\"x_ag\":{},\"dust_min\":{},\"adults\":{},\"households\":{},\"businesses\":{},\"days\":{}}},\"series\":[{series}]}}",
        sc.name,
        e.slice(),
        e.slice(),
        sc.dl.dust_min,
        e.adults().len(),
        e.households().len(),
        e.firms().len(),
        sc.days
    );
    fs::write(format!("{}.json", file.display()), json).unwrap();
    fs::write(format!("{}.csv", file.display()), csv).unwrap();
    if let Some(t) = e.finish_trace() {
        fs::write(format!("{}.trace.json", file.display()), t).unwrap();
    }
}

fn opt(v: Option<f64>) -> String {
    v.map_or("null".to_string(), |x| format!("{x:.6}"))
}

fn metrics(m: &Metrics) -> String {
    format!(
        "{{\"gini\":{:.6},\"mm\":{:.4},\"b20\":{:.4},\"b40\":{:.4},\"t10\":{:.4},\"t1\":{:.4},\"palma\":{:.4},\"atk1\":{:.4},\"theil\":{:.4},\"pov\":{:.4},\"mean\":{:.0}}}",
        m.gini, m.median_mean, m.bottom20, m.bottom40, m.top10, m.top1, m.palma, m.atkinson, m.theil, m.poverty, m.mean
    )
}

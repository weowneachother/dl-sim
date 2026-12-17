//! Simulador de difusión (SIMULATOR.md fase 2: S1, S2, S3, S8).
//!
//! Uso: `dl-sim scenarios/difusion.toml` → `runs/<name>/n<N>_xmin<X>.csv`, una fila por muestra.
//! El comportamiento de los agentes puede usar floats; las reglas de estado son las de `dl-core`.

use std::{fs, io::Write, path::PathBuf, time::Instant};

use dl_core::{Params, State, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
struct Scenario {
    name: String,
    seed: u64,
    ticks: usize,
    /// Intercambios por tick, como fracción de n.
    exchanges_per_node: f64,
    sample_every: usize,
    network: Network,
    x: XDist,
    sweep: Sweep,
}

#[derive(Deserialize, Clone)]
struct Network {
    /// Aristas por nodo nuevo en Barabási–Albert (clientes de negocios grandes).
    ba_m: usize,
    /// Vecinos a cada lado en el anillo local (burbujas, §XII del paper).
    local_k: usize,
    /// Probabilidad de que un par salga del anillo local en vez de la red BA.
    local_p: f64,
}

#[derive(Deserialize, Clone)]
struct XDist {
    /// Probabilidad de que una parte no negocie nada (x = 0, solo aplica x_min).
    handshake_p: f64,
    /// Si negocia, x es log-uniforme en [lo, hi].
    lo: f64,
    hi: f64,
}

#[derive(Deserialize, Clone)]
struct Sweep {
    n: Vec<usize>,
    x_min: Vec<f64>,
    /// Umbral de polvo θ en unidades (experimental).
    #[serde(default)]
    dust_min: Vec<i64>,
}

const COLUMNS: &str = "tick,exchanges,nnz,entries_mean,entries_p50,entries_p99,entries_max,density,\
frac_lt_100,frac_lt_10k,self_mean,self_p10,self_p50,self_p90,frac_self_lt_50,activated,\
ns_per_entry,touched_mean";

fn main() {
    let path = std::env::args().nth(1).expect("uso: dl-sim <escenario.toml>");
    let sc: Scenario = toml::from_str(&fs::read_to_string(&path).expect("leer escenario")).expect("TOML válido");
    let out_dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&out_dir).unwrap();

    let jobs: Vec<(usize, f64)> =
        sc.sweep.n.iter().flat_map(|&n| sc.sweep.x_min.iter().map(move |&x| (n, x))).collect();
    let dusts = if sc.sweep.dust_min.is_empty() { vec![0] } else { sc.sweep.dust_min.clone() };
    let jobs: Vec<(usize, f64, i64)> =
        jobs.into_iter().flat_map(|(n, x)| dusts.iter().map(move |&d| (n, x, d))).collect();
    std::thread::scope(|scope| {
        for &(n, x_min, dust) in &jobs {
            let (sc, out_dir) = (&sc, &out_dir);
            scope.spawn(move || {
                let file = out_dir.join(format!("n{n}_xmin{x_min}_dust{dust}.csv"));
                let t = Instant::now();
                run(sc, n, x_min, dust, &file);
                eprintln!("{} listo en {:.1}s", file.display(), t.elapsed().as_secs_f64());
            });
        }
    });
}

fn to_x(f: f64) -> i64 {
    (f * X_SCALE as f64).round() as i64
}

/// Red de libre escala más anillo local. Devuelve la lista de aristas BA.
fn barabasi_albert(n: usize, m: usize, rng: &mut ChaCha8Rng) -> Vec<(u32, u32)> {
    let mut edges = Vec::with_capacity(n * m);
    let mut ends: Vec<u32> = Vec::with_capacity(2 * n * m);
    for i in 0..=m {
        for j in 0..i {
            edges.push((i as u32, j as u32));
            ends.extend([i as u32, j as u32]);
        }
    }
    for i in (m + 1)..n {
        let mut targets = Vec::with_capacity(m);
        while targets.len() < m {
            let t = ends[rng.random_range(0..ends.len())];
            if !targets.contains(&t) {
                targets.push(t);
            }
        }
        for t in targets {
            edges.push((i as u32, t));
            ends.extend([i as u32, t]);
        }
    }
    edges
}

fn sample_x(d: &XDist, rng: &mut ChaCha8Rng) -> i64 {
    if rng.random_bool(d.handshake_p) {
        return 0;
    }
    let (lo, hi) = (d.lo.ln(), d.hi.ln());
    to_x(rng.random_range(lo..=hi).exp())
}

fn run(sc: &Scenario, n: usize, x_min: f64, dust_min: i64, file: &PathBuf) {
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed ^ (n as u64) << 20);
    let mut state = State::new(Params { x_min: to_x(x_min), dust_min, min_per_relation: false, reserve_max: U / 2 });
    for _ in 1..n {
        state.create_account();
    }
    let edges = barabasi_albert(n, sc.network.ba_m, &mut rng);
    let per_tick = ((n as f64) * sc.exchanges_per_node).round().max(1.0) as usize;

    let mut out = fs::File::create(file).unwrap();
    writeln!(out, "{COLUMNS}").unwrap();
    let (mut exchanges, mut win_ns, mut win_touched, mut win_ex) = (0u64, 0u128, 0u64, 0u64);

    for tick in 1..=sc.ticks {
        for _ in 0..per_tick {
            let (a, b) = if rng.random_bool(sc.network.local_p) {
                let a = rng.random_range(0..n);
                let off = rng.random_range(1..=sc.network.local_k);
                let b = if rng.random_bool(0.5) { (a + off) % n } else { (a + n - off) % n };
                (a as u32, b as u32)
            } else {
                let (a, b) = edges[rng.random_range(0..edges.len())];
                if rng.random_bool(0.5) { (a, b) } else { (b, a) }
            };
            let (xa, xb) = (sample_x(&sc.x, &mut rng), sample_x(&sc.x, &mut rng));
            let t = Instant::now();
            let touched = state.exchange(a, b, xa, xb).expect("intercambio válido");
            win_ns += t.elapsed().as_nanos();
            win_touched += touched as u64;
            win_ex += 1;
            exchanges += 1;
        }
        if tick % sc.sample_every == 0 || tick == sc.ticks {
            debug_assert!(state.check_invariants().is_ok());
            let row = metrics(&state, tick, exchanges, win_ns, win_touched, win_ex);
            writeln!(out, "{row}").unwrap();
            (win_ns, win_touched, win_ex) = (0, 0, 0);
        }
    }
    state.check_invariants().expect("invariantes al final de la corrida");
}

fn pct<T: Copy>(sorted: &[T], p: f64) -> T {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn metrics(s: &State, tick: usize, exchanges: u64, ns: u128, touched: u64, ex: u64) -> String {
    let n = s.len();
    let mut entries: Vec<usize> = s.accounts.iter().map(|a| a.holdings.len()).collect();
    entries.sort_unstable();
    let nnz: usize = entries.iter().sum();
    let (mut lt100, mut lt10k) = (0usize, 0usize);
    let mut selfw: Vec<f64> = Vec::with_capacity(n);
    for (i, a) in s.accounts.iter().enumerate() {
        for h in a.holdings.values() {
            lt100 += (h.w < 100) as usize;
            lt10k += (h.w < 10_000) as usize;
        }
        selfw.push(a.holdings.get(&(i as u32)).map_or(0, |h| h.w) as f64 / U as f64);
    }
    selfw.sort_unstable_by(f64::total_cmp);
    let self_mean = selfw.iter().sum::<f64>() / n as f64;
    let self_lt50 = selfw.iter().filter(|&&x| x < 0.5).count() as f64 / n as f64;
    let activated = s.accounts.iter().filter(|a| a.activated).count();
    format!(
        "{tick},{exchanges},{nnz},{:.3},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{activated},{:.2},{:.2}",
        nnz as f64 / n as f64,
        pct(&entries, 0.5),
        pct(&entries, 0.99),
        entries[n - 1],
        nnz as f64 / (n * n) as f64,
        lt100 as f64 / nnz as f64,
        lt10k as f64 / nnz as f64,
        self_mean,
        pct(&selfw, 0.1),
        pct(&selfw, 0.5),
        pct(&selfw, 0.9),
        self_lt50,
        if touched > 0 { ns as f64 / touched as f64 } else { 0.0 },
        if ex > 0 { touched as f64 / ex as f64 } else { 0.0 },
    )
}

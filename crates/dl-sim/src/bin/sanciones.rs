//! Fase 5 (S9): ¿las sanciones de §8c.5 hacen que evadir no convenga?
//!
//! Uso: `sanciones scenarios/sanciones.toml` → `runs/<name>/{evasion,errores}.csv`.
//! Modelo por vendedor y época (Q23: se reparte la utilidad declarada):
//! - cada venta da utilidad `m · ticket`; si va a la dirección declarada, el dueño se queda `σ` de ella
//!   (su autopropiedad) y el resto va a sus dueños; si la cobra por fuera (evade), se queda el 100%.
//! - cada venta evadida tiene factura DL firmada y el comprador la denuncia con probabilidad `q` (§8c.3).
//! - sanción (§8c.5): cada evasión probada queda activa `N` épocas; desde la 2ª activa, la k-ésima entrega
//!   `2^(k−2)%` de la autopropiedad (σ baja en esa fracción) a dueños y denunciante. La reputación queda
//!   multiplicada por `γ^activas` (se reporta, no entra al ingreso).
//! - `count = "prueba"`: cada factura probada es una evasión (texto actual). `"epoca"`: todas las pruebas de una
//!   época cuentan como una sola.
//! - `count = "multa:M"` (Q26): cada factura probada genera una deuda `M · utilidad · (1 − σ)` (lo que no recibieron
//!   los dueños, multiplicado); `"multa:inv_q"` usa `M = 1/q`. Se cobra transfiriendo cartera: primero tenencias de
//!   otros, luego autopropiedad, valoradas a `value_epochs` épocas de su flujo. Lo que no alcanza queda impago.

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
    /// Tasa de facturas con `pay_to` equivocada por error honesto (no por evadir).
    errors: Vec<f64>,
    /// Ingreso por tenencias de otras cuentas (cascada), como fracción de la utilidad propia.
    #[serde(default)]
    holdings: Vec<f64>,
    /// Épocas de memoria para la reincidencia en el modo "epoca_hist".
    #[serde(default = "thirteen")]
    memory: usize,
    /// Épocas de flujo con que se valora la cartera al cobrar una multa.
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
    /// Ventas por época (2016 bloques ≈ 2 semanas).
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

/// Una vida de `epochs` épocas evadiendo la fracción `e` de las ventas.
/// Modos: "prueba" y "epoca" sancionan solo la autopropiedad; "epoca_hist" cuenta una evasión por época con
/// memoria de `memory` épocas y sanciona **toda la cartera** (autopropiedad y tenencias de otros).
fn life(rng: &mut ChaCha8Rng, sc: &Scenario, s: &Seller, q: f64, e: f64, mode: &str, h: f64) -> Outcome {
    let fine = mode.strip_prefix("multa:").map(|m| if m == "inv_q" { 1.0 / q } else { m.parse::<f64>().unwrap() });
    let per_epoch = mode != "prueba";
    let whole = mode == "epoca_hist";
    let memory = if whole { sc.memory } else { sc.n_active };
    let mut sigma = sc.sigma0;
    let mut pi = 1.0; // fracción que conserva de sus tenencias de otros
    let mut active: Vec<usize> = Vec::new(); // época en que se probó cada evasión activa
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

fn main() {
    let path = std::env::args().nth(1).expect("uso: sanciones <escenario.toml>");
    let sc: Scenario = toml::from_str(&fs::read_to_string(&path).expect("leer escenario")).expect("TOML válido");
    let dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&dir).unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(sc.seed);

    // Evasión deliberada: ingreso del dueño relativo a no evadir nunca.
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

    // Errores honestos: facturas con `pay_to` equivocada, denunciadas con la q más alta.
    let mut out = fs::File::create(dir.join("errores.csv")).unwrap();
    writeln!(out, "count,seller,error_rate,q,sigma_end,proofs,income_rel").unwrap();
    let q = sc.q.iter().copied().fold(0.0, f64::max);
    for count in &sc.count {
        for s in &sc.sellers {
            for &err in &sc.errors {
                let honest = life(&mut rng, &sc, s, q, 0.0, count, 0.0).income;
                let (mut sig, mut pr, mut inc) = (0.0, 0.0, 0.0);
                for _ in 0..sc.runs {
                    // Un error se comporta como una venta "evadida" que el vendedor no buscó.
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
    println!("listo");
}

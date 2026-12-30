//! Calibration of `k` (§5): `vsize = bytes + k · portfolio_entries_touched`.
//!
//! Usage: `costo_tx` → `runs/costo_tx/costo.csv`. Measures the time of an `EXCHANGE` in `dl-core` by how many
//! portfolio entries it touches, and compares it with verifying a Schnorr signature (secp256k1, Bitcoin's) to express
//! the cost of an entry in "equivalent bytes" of a typical tx.

use std::{fs, hint::black_box, io::Write, time::Instant};

use dl_core::{Params, State, U, X_SCALE};
use secp256k1::{Keypair, Message, SECP256K1};

/// Bytes of an `EXCHANGE` tx without portfolios: 2 accounts, 2 fractions, `deal_ref`, nonce/fee and 2 Schnorr
/// signatures.
const TX_BYTES: f64 = 8.0 * 2.0 + 8.0 * 2.0 + 32.0 + 16.0 + 64.0 * 2.0;

fn schnorr_us() -> f64 {
    let kp = Keypair::from_seckey_slice(SECP256K1, &[7u8; 32]).unwrap();
    let msg = Message::from_digest([9u8; 32]);
    let sig = SECP256K1.sign_schnorr_no_aux_rand(msg.as_ref(), &kp);
    let pk = kp.x_only_public_key().0;
    let n = 20_000;
    let t = Instant::now();
    for _ in 0..n {
        black_box(SECP256K1.verify_schnorr(&sig, msg.as_ref(), &pk).unwrap());
    }
    t.elapsed().as_secs_f64() * 1e6 / n as f64
}

/// State where account 1 has `e` equal entries in its portfolio (no dust: θ = 1).
fn with_portfolio(e: usize) -> State {
    let mut s = State::new(Params { x_min: X_SCALE / 100, dust_min: 1, min_per_relation: false, reserve_max: U / 2 });
    s.create_account();
    let a = s.create_account();
    for _ in 0..e {
        let c = s.create_account();
        s.exchange(a, c, X_SCALE / 100, 0).unwrap();
    }
    s
}

const HELP: &str = r#"costo_tx — calibrate the cost of a transaction portfolio entry

Usage: costo_tx

Arguments:
  (none)

Writes:
  runs/costo_tx/costo.csv

Options:
  -h, --help  Show this help and exit.
"#;

fn main() {
    dl_sim::check_help(HELP);
    fs::create_dir_all("runs/costo_tx").unwrap();
    let mut out = fs::File::create("runs/costo_tx/costo.csv").unwrap();
    let sig = schnorr_us();
    // Cost of validating the "fixed" tx: 2 signatures. That costs TX_BYTES vbytes → µs per vbyte.
    let us_per_vbyte = 2.0 * sig / TX_BYTES;
    writeln!(out, "entries,touched,us_exchange,us_per_entry,schnorr_us,us_per_vbyte,k_equiv").unwrap();
    for e in [10usize, 100, 1_000, 3_000, 10_000] {
        let base = with_portfolio(e);
        let reps = (200_000 / e).max(20);
        let (mut t_total, mut touched) = (0.0, 0usize);
        for i in 0..reps {
            let mut s = base.clone();
            let b = s.create_account();
            let t = Instant::now();
            touched += black_box(s.exchange(2, b, X_SCALE / 100, 0).unwrap());
            t_total += t.elapsed().as_secs_f64() * 1e6;
            black_box(i);
        }
        let us = t_total / reps as f64;
        let per = us / (touched as f64 / reps as f64);
        writeln!(out, "{e},{},{us:.2},{per:.4},{sig:.2},{us_per_vbyte:.4},{:.1}", touched / reps, per / us_per_vbyte).unwrap();
        println!("e={e} {us:.1} µs, {per:.3} µs/entry, k≈{:.1}", per / us_per_vbyte);
    }
}

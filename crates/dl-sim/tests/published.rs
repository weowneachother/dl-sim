//! Small-scale checks of the results in docs/RESULTS.md. Each test runs a real binary on a reduced scenario.
//! They include the results that go against the design: if a change makes one of those disappear, we want to know.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

type Row = HashMap<String, String>;

/// Runs `bin` on `scenario` in an empty directory and returns that directory.
fn run(test: &str, bin: &str, scenario: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("scenario.toml"), scenario).unwrap();
    let out = Command::new(bin).arg("scenario.toml").current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    dir
}

fn csv(path: PathBuf) -> Vec<Row> {
    let text = fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    lines.map(|l| head.iter().map(|h| h.to_string()).zip(l.split(',').map(String::from)).collect()).collect()
}

fn num(row: &Row, col: &str) -> f64 {
    row[col].parse().unwrap()
}

fn find<'a>(rows: &'a [Row], want: &[(&str, &str)]) -> &'a Row {
    rows.iter().find(|r| want.iter().all(|(k, v)| r[*k] == *v)).unwrap_or_else(|| panic!("no row {want:?}"))
}

const REPUTATION: &str = r#"
name = "t"
seed = 11
n = 600
ba_m = 3
p2p_per_node = 5
x_min = 0.01
dust_min = 10000
sybils = [0, 600]
donors = [10]
cost_n = [300]
"#;

/// S5: with uniform teleport, N Sybils among n honest accounts take about N/(n+N) of the reputation for free.
/// Seeding from genesis keeps them small.
#[test]
fn sybils_capture_uniform_teleport_but_not_a_seeded_one() {
    let dir = run("sybil", env!("CARGO_BIN_EXE_reputacion"), REPUTATION);
    let rows = csv(dir.join("runs/t/sybil.csv"));
    for attack in ["estrella", "granja", "granja_aval"] {
        let uniform = find(&rows, &[("attack", attack), ("teleport", "uniforme"), ("sybils", "600")]);
        let seeded = find(&rows, &[("attack", attack), ("teleport", "genesis"), ("sybils", "600")]);
        assert!((num(uniform, "group_rep_share") - 0.5).abs() < 0.03, "{attack}: {uniform:?}");
        assert!(num(seeded, "group_rep_share") < 0.02, "{attack}: {seeded:?}");
    }
}

/// S6: donated shares carry no reputation when only endorsed shares count.
#[test]
fn donations_do_not_buy_reputation() {
    let dir = run("donation", env!("CARGO_BIN_EXE_reputacion"), REPUTATION);
    let rows = csv(dir.join("runs/t/donacion.csv"));
    let on = find(&rows, &[("donors", "10"), ("endorsed_only", "true")]);
    let off = find(&rows, &[("donors", "10"), ("endorsed_only", "false")]);
    assert_eq!(num(on, "donors_rep_share"), 0.0);
    assert!(num(off, "donors_rep_share") > 0.0);
}

/// S9, a negative result: a seller who hides every sale and holds nothing else earns 1/σ = 2 times as much,
/// even when one invoice in ten is reported.
#[test]
fn sanctions_do_not_deter_full_evasion() {
    let dir = run(
        "evasion",
        env!("CARGO_BIN_EXE_sanciones"),
        r#"
name = "t"
seed = 17
runs = 10
epochs = 26
sigma0 = 0.5
n_active = 2
gamma = 0.5
q = [0.1]
evade = [0.1, 1.0]
count = ["prueba"]
errors = [0.001]
holdings = [0.0]

[[sellers]]
kind = "super"
sales = 8400
ticket = 30.0
margin = 0.03
"#,
    );
    let rows = csv(dir.join("runs/t/evasion.csv"));
    let full = rows.iter().find(|r| num(r, "evade") == 1.0).unwrap();
    let partial = rows.iter().find(|r| num(r, "evade") == 0.1).unwrap();
    assert!((num(full, "income_rel") - 2.0).abs() < 0.01, "{full:?}");
    assert!(num(partial, "income_rel") < 1.0, "{partial:?}");
}

/// Same scenario and seed, same output, apart from the `secs` column (wall-clock time).
#[test]
fn economy_is_reproducible() {
    let scenario = include_str!("../../../scenarios/tuvalu_smoke.toml");
    let read = |test| {
        let dir = run(test, env!("CARGO_BIN_EXE_economia"), scenario).join("runs/tuvalu_smoke");
        let mut rows = csv(dir.join("xmin0.01_xag0.005.csv"));
        assert_eq!(rows.len(), 3);
        rows.iter_mut().for_each(|r| assert!(r.remove("secs").is_some()));
        rows
    };
    assert!(read("economy_a") == read("economy_b"), "two runs with the same seed differ");
}

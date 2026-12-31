use std::collections::BTreeMap;

use dl_core::*;
use proptest::prelude::*;

const PCT: i64 = X_SCALE / 100;

fn st(x_min: i64, n: usize) -> State {
    let mut s = State::new(Params { x_min, dust_min: 0, min_per_relation: true, reserve_max: U / 2 });
    for _ in 1..n {
        s.create_account();
    }
    s
}

#[test]
fn ejemplo_4_5() {
    let mut s = st(0, 3);
    let (a, b, c) = (0, 1, 2);
    s.exchange(a, b, 10 * PCT, 5 * PCT).unwrap();
    s.exchange(a, c, 20 * PCT, 20 * PCT).unwrap();
    let pct = |h: Holding| h.w / (U / 100);
    assert_eq!([pct(s.holding(a, a)), pct(s.holding(a, b)), pct(s.holding(a, c))], [72, 4, 20]);
    assert_eq!([pct(s.holding(c, c)), pct(s.holding(c, a)), pct(s.holding(c, b))], [80, 18, 1]);
    assert_eq!([pct(s.holding(b, b)), pct(s.holding(b, a))], [95, 10]);
    s.check_invariants().unwrap();
}

#[test]
fn minimo_forzado_y_activacion() {
    let mut s = st(PCT, 3);
    s.exchange(0, 1, 0, 0).unwrap();
    assert_eq!(s.holding(1, 0).w, U / 100);
    assert_eq!(s.holding(0, 1).w, U / 100);
    assert!(s.is_activated(1));
    // Second exchange of the same pair: no minimum, (0, 0) moves nothing.
    let antes = s.accounts.clone();
    s.exchange(1, 0, 0, 0).unwrap();
    assert_eq!(s.accounts, antes);
    // Two accounts that are not activated do not activate each other.
    let mut t = st(PCT, 3);
    t.exchange(1, 2, 0, 0).unwrap();
    assert!(!t.is_activated(1) && !t.is_activated(2));
}

#[test]
fn donacion_no_avala() {
    let mut s = st(0, 2);
    s.donate(1, 0, 1, U).unwrap();
    assert_eq!(s.holding(0, 1), Holding { w: U, we: 0, s: 0, r: 0 });
    s.check_invariants().unwrap();
    // The Sybil (1) gave itself away entirely to genesis: it gains no reputation.
    let r = reputation(&s);
    assert_eq!(r[1], 0);
}

#[test]
fn donacion_y_luego_intercambio_lava_el_aval() {
    let mut s = st(0, 3);
    s.donate(1, 0, 1, U / 2).unwrap();
    s.exchange(0, 2, 50 * PCT, 0).unwrap();
    // 2 received by exchange half of what was donated: it enters endorsed.
    assert_eq!(s.holding(2, 1), Holding { w: U / 4, we: U / 4, s: 0, r: 0 });
    assert_eq!(s.holding(0, 1).we, 0);
    s.check_invariants().unwrap();
}

#[test]
fn stake_congelado() {
    let mut s = st(0, 2);
    s.stake(0, 0, U / 2).unwrap();
    s.exchange(0, 1, X_SCALE, 0).unwrap();
    // Only the free half is exchanged; what is staked stays with 0.
    assert_eq!(s.holding(0, 0), Holding { w: U / 2, we: U / 2, s: U / 2, r: 0 });
    assert!(matches!(s.donate(0, 1, 0, 1), Err(Error::InsufficientHolding { .. })));
    assert_eq!(s.slash(0, 1), Ok(U / 2));
    assert_eq!(s.holding(1, 0), Holding { w: U, we: U / 2, s: 0, r: 0 });
    s.check_invariants().unwrap();
}

#[test]
fn alcancia_junta_ventas_chicas() {
    let mut s = State::new(Params { x_min: 0, dust_min: 10_000, min_per_relation: true, reserve_max: U / 2 });
    let (sup, cli) = (s.create_account(), s.create_account());
    // On each sale, the supermarket owes 50 units of its self-ownership (x = 5·10⁻⁷), below θ.
    let x = X_SCALE / 2_000_000;
    for _ in 0..199 {
        s.exchange(sup, cli, x, 0).unwrap();
    }
    assert_eq!(s.holding(cli, sup).w, 0, "does not reach θ yet");
    s.exchange(sup, cli, x, 0).unwrap();
    assert_eq!(s.holding(cli, sup).w, 10_000, "sale 200 completes the portion");
    assert_eq!(s.relations[&(sup.min(cli), sup.max(cli))].owed, [0, 0]);
    s.check_invariants().unwrap();
}

#[test]
fn reserva_congelada_y_solo_baja() {
    let mut s = st(0, 1);
    assert_eq!(s.create_account_with_reserve(U / 2 + 1), Err(Error::ReserveOutOfRange(U / 2 + 1)));
    let a = s.create_account_with_reserve(U / 10).unwrap();
    s.exchange(a, 0, X_SCALE, 0).unwrap();
    // It gives away 100% of what is free, but the reserved 10% stays.
    assert_eq!(s.holding(a, a).w, U / 10);
    assert!(matches!(s.donate(a, 0, a, 1), Err(Error::InsufficientHolding { .. })));
    assert_eq!(s.lower_reserve(a, U / 5), Err(Error::ReserveOutOfRange(U / 5)));
    s.lower_reserve(a, U / 20).unwrap();
    s.donate(a, 0, a, U / 20).unwrap();
    assert_eq!(s.holding(a, a).w, U / 20);
    s.check_invariants().unwrap();
}

#[test]
fn errores() {
    let mut s = st(0, 2);
    assert_eq!(s.exchange(0, 0, 0, 0), Err(Error::SameAccount));
    assert_eq!(s.exchange(0, 9, 0, 0), Err(Error::UnknownAccount(9)));
    assert_eq!(s.exchange(0, 1, X_SCALE + 1, 0), Err(Error::FractionOutOfRange(X_SCALE + 1)));
    assert!(matches!(s.donate(0, 1, 1, 1), Err(Error::InsufficientHolding { .. })));
    assert_eq!(s.donate(0, 1, 0, 0), Err(Error::NonPositiveAmount(0)));
    assert_eq!(s, st(0, 2));
}

#[test]
fn reputacion_fluye_por_aval() {
    let mut s = st(0, 4);
    s.exchange(0, 1, 10 * PCT, 10 * PCT).unwrap();
    s.exchange(1, 2, 10 * PCT, 10 * PCT).unwrap();
    let r = reputation(&s);
    assert_eq!(r[3], 0, "an account without endorsement has no reputation");
    assert!(r[0] > 0 && r[1] > 0 && r[2] > 0);
    let total: u64 = r.iter().sum();
    assert!(REP_SCALE - total < 1_000, "rounding loss: {}", REP_SCALE - total);
}

#[test]
fn cascada_reparte_por_w() {
    let mut s = st(0, 3);
    s.exchange(0, 1, 30 * PCT, 0).unwrap(); // 1 owns 30% of 0
    s.exchange(1, 2, 50 * PCT, 0).unwrap(); // 2 owns 50% of 1 (and 15% of 0)
    let idx = OwnersIndex::build(&s);
    let res = cascade(&idx, 0, 1_000_000, 1, 64);
    // 0 keeps 70%; 2 receives 15% directly + half of the 15% that reaches 1.
    assert_eq!(res.kept[&0], 700_000);
    assert_eq!(res.kept[&1], 75_000);
    assert_eq!(res.kept[&2], 225_000);
}

#[test]
fn cascada_ciclo_sin_autopropiedad_termina() {
    let mut s = st(0, 2);
    s.exchange(0, 1, X_SCALE, X_SCALE).unwrap(); // they exchange 100%
    let idx = OwnersIndex::build(&s);
    let res = cascade(&idx, 0, 1_000, 1, 10);
    assert_eq!(res.hops, 10);
    assert_eq!(res.in_flight, 1_000);
}

/// 0 ← 1 ← 2: 1 owns 15% of 0, 2 owns 15% of 0 and 50% of 1 (as in `cascada_reparte_por_w`).
fn red_embargo() -> State {
    let mut s = st(0, 3);
    s.exchange(0, 1, 30 * PCT, 0).unwrap();
    s.exchange(1, 2, 50 * PCT, 0).unwrap();
    s
}

fn kept(res: &CascadeResult, i: AccountId) -> u64 {
    res.kept.get(&i).copied().unwrap_or(0)
}

#[test]
fn embargo_sin_deuda_no_cambia_nada() {
    let s = red_embargo();
    let idx = OwnersIndex::build(&s);
    let plain = cascade(&idx, 0, 1_000_000, 1, 64);
    // The debt of whoever distributes does not garnish its own income; that of 2 does not matter if 2 has no owners.
    let mut debts = Debts::from([(0, 500_000), (2, 500_000)]);
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    assert_eq!(res, plain);
    assert_eq!(debts, Debts::from([(0, 500_000), (2, 500_000)]));
    assert!(s.debts().is_empty());
}

#[test]
fn embargo_parcial() {
    let s = red_embargo();
    let idx = OwnersIndex::build(&s);
    let mut debts = Debts::from([(1, 50_000)]);
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    // 150k reaches 1: 50k goes to its owner 2; of the remaining 100k, 1 keeps 50k and distributes 50k.
    assert_eq!((kept(&res, 0), kept(&res, 1), kept(&res, 2)), (700_000, 50_000, 250_000));
    assert_eq!(res.embargoed, BTreeMap::from([(1, 50_000)]));
    assert!(debts.is_empty(), "debt settled: {debts:?}");
}

#[test]
fn embargo_exacto() {
    let s = red_embargo();
    let idx = OwnersIndex::build(&s);
    let mut debts = Debts::from([(1, 150_000)]);
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    assert_eq!((kept(&res, 0), kept(&res, 1), kept(&res, 2)), (700_000, 0, 300_000));
    assert_eq!(res.embargoed, BTreeMap::from([(1, 150_000)]));
    assert!(debts.is_empty());
}

#[test]
fn embargo_deuda_mayor_que_flujo() {
    let mut s = red_embargo();
    s.meta_mut(1).debt = 1_000_000;
    let idx = OwnersIndex::build(&s);
    let mut debts = s.debts();
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    assert_eq!((kept(&res, 0), kept(&res, 1), kept(&res, 2)), (700_000, 0, 300_000));
    assert_eq!(debts, Debts::from([(1, 850_000)]));
    s.settle_embargo(&res.embargoed);
    assert_eq!(s.meta(1).debt, 850_000);
    assert_eq!(s.debts(), debts);
}

#[test]
fn embargo_en_cascada_deudor_dueno_de_deudor() {
    // 0 ← 1 ← 2 ← 3: owners of 0 = {1: 15%, 2: 7.5%, 3: 7.5%}, of 1 = {2: 25%, 3: 25%}, of 2 = {3: 50%}.
    let mut s = red_embargo();
    s.create_account();
    s.exchange(2, 3, 50 * PCT, 0).unwrap();
    let idx = OwnersIndex::build(&s);
    let mut debts = Debts::from([(1, u128::MAX / 2), (2, u128::MAX / 2)]);
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    // 1 and 2 are in debt: everything that reaches them continues to 3, including what 2 receives from the
    // garnishment of 1.
    assert_eq!((kept(&res, 0), kept(&res, 1), kept(&res, 2), kept(&res, 3)), (700_000, 0, 0, 300_000));
    // 1 receives 150k; 2 receives 75k directly + 75k from the garnishment of 1.
    assert_eq!(res.embargoed, BTreeMap::from([(1, 150_000), (2, 150_000)]));
    assert_eq!(res.dust_owed + res.in_flight, 0);
}

/// Regression: debt smaller than the number of owners of the debtor. The floor gives 0 to each; the remainder goes to
/// the largest owner and the debt is settled (before, it stayed at 1 forever, with the garnishment and the penalty
/// active).
#[test]
fn embargo_salda_deuda_chica_con_varios_duenos() {
    let mut s = st(0, 4);
    s.exchange(0, 1, 30 * PCT, 0).unwrap();
    s.exchange(1, 2, 20 * PCT, 0).unwrap();
    s.exchange(1, 3, 20 * PCT, 0).unwrap();
    s.meta_mut(1).debt = 1;
    let idx = OwnersIndex::build(&s);
    let mut debts = s.debts();
    let res = cascade_embargo(&idx, &mut debts, 0, 1_000_000, 1, 64);
    assert!(debts.is_empty(), "{debts:?}");
    assert_eq!(res.embargoed, BTreeMap::from([(1, 1)]));
    assert_eq!(res.kept.values().sum::<u64>() + res.dust_owed + res.in_flight, 1_000_000);
    s.settle_embargo(&res.embargoed);
    assert_eq!(s.meta(1).debt, 0);
}

/// `apply_embargo` = cascade with the state's debts + deduction; `has_dist_bind` looks at type, rail and validity.
#[test]
fn embargo_aplicado_al_estado_y_direccion_de_distribucion() {
    let mut s = red_embargo();
    s.bind(0, 1, b"D".to_vec(), BindKind::Dist, 10).unwrap();
    s.bind(0, 2, b"V".to_vec(), BindKind::Sale, 10).unwrap();
    assert!(s.has_dist_bind(0, 1, 10) && !s.has_dist_bind(0, 1, 9));
    assert!(!s.has_dist_bind(0, 2, 10) && !s.has_dist_bind(0, 3, 10) && !s.has_dist_bind(1, 1, 10));
    s.unbind(0, 1, b"D", 20).unwrap();
    let el = s.epoch_len;
    assert!(s.has_dist_bind(0, 1, 20 + el - 1) && !s.has_dist_bind(0, 1, 20 + el));

    // Without debts it touches nothing.
    let before = s.clone();
    assert!(s.apply_embargo(0, 1_000_000, 1, 64).is_empty());
    assert_eq!(s, before);
    // With debt: the same as `embargo_deuda_mayor_que_flujo`, already deducted.
    s.meta_mut(1).debt = 1_000_000;
    let e = s.apply_embargo(0, 1_000_000, 1, 64);
    assert_eq!(e, BTreeMap::from([(1, 150_000)]));
    assert_eq!(s.meta(1).debt, 850_000);
    assert!(s.apply_embargo(0, 0, 1, 64).is_empty());
    assert_eq!(s.meta(1).debt, 850_000);
}

#[derive(Debug, Clone)]
enum Op {
    Create,
    CreateReserved(i64),
    LowerReserve(u32, i64),
    Exchange(u32, u32, i64, i64),
    Donate(u32, u32, u32, i64),
    Stake(u32, u32, i64),
    Unstake(u32, u32, i64),
    Slash(u32, u32),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        1 => Just(Op::Create),
        1 => (0..=U).prop_map(Op::CreateReserved),
        1 => (0u32..16, 0..=U).prop_map(|(a, r)| Op::LowerReserve(a, r)),
        6 => (0u32..16, 0u32..16, 0..=X_SCALE, 0..=X_SCALE).prop_map(|(a, b, x, y)| Op::Exchange(a, b, x, y)),
        3 => (0u32..16, 0u32..16, 0u32..16, 1..=U).prop_map(|(a, c, j, n)| Op::Donate(a, c, j, n)),
        2 => (0u32..16, 0u32..16, 1..=U).prop_map(|(a, j, n)| Op::Stake(a, j, n)),
        1 => (0u32..16, 0u32..16, 1..=U).prop_map(|(a, j, n)| Op::Unstake(a, j, n)),
        1 => (0u32..16, 0u32..16).prop_map(|(a, c)| Op::Slash(a, c)),
    ]
}

fn run(x_min: i64, dust: i64, ops: &[Op]) -> State {
    let mut s = st(x_min, 4);
    s.params.dust_min = dust;
    for o in ops {
        let before = s.clone();
        let r = match *o {
            Op::Create => {
                s.create_account();
                Ok(())
            }
            Op::CreateReserved(r) => s.create_account_with_reserve(r).map(|_| ()),
            Op::LowerReserve(a, r) => {
                let cur = s.holding(a, a).r;
                s.lower_reserve(a, if cur > 0 { r % (cur + 1) } else { r })
            }
            Op::Exchange(a, b, x, y) => s.exchange(a, b, x, y).map(|_| ()),
            Op::Donate(a, c, j, n) => {
                let h = s.holding(a, j);
                let have = h.w - h.s;
                s.donate(a, c, j, if have > 0 { 1 + (n - 1) % have } else { n })
            }
            Op::Stake(a, j, n) => {
                let h = s.holding(a, j);
                let free = h.we - h.s;
                s.stake(a, j, if free > 0 { 1 + (n - 1) % free } else { n })
            }
            Op::Unstake(a, j, n) => {
                let st = s.holding(a, j).s;
                s.unstake(a, j, if st > 0 { 1 + (n - 1) % st } else { n })
            }
            Op::Slash(a, c) => s.slash(a, c).map(|_| ()),
        };
        if r.is_err() {
            assert_eq!(s, before, "an invalid op must not touch the state");
        }
        s.check_invariants().unwrap();
    }
    s
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn invariantes_en_cada_paso(x_min in 0..=5 * PCT, dust in prop::sample::select(vec![0i64, 100, 10_000, 1_000_000]), ops in prop::collection::vec(op(), 0..200)) {
        run(x_min, dust, &ops);
    }

    #[test]
    fn reputacion_determinista_y_acotada(ops in prop::collection::vec(op(), 0..150)) {
        let s = run(PCT, 0, &ops);
        let r1 = reputation(&s);
        prop_assert_eq!(&r1, &reputation(&s.clone()));
        let total: u64 = r1.iter().sum();
        prop_assert!(total <= REP_SCALE);
        prop_assert!(REP_SCALE - total < 1_000_000, "leakage {}", REP_SCALE - total);
        for i in 0..s.len() {
            if !s.is_activated(i as u32) {
                // It only receives reputation if someone has it endorsed (by flow or by being in the portfolio of
                // genesis).
                let avalada = (0..s.len()).any(|k| k != i && s.holding(k as u32, i as u32).we > 0);
                prop_assert!(r1[i] == 0 || avalada);
            }
        }
    }

    #[test]
    fn cascada_conserva(ops in prop::collection::vec(op(), 0..150), a in 0u32..4, amount in 0u64..10_000_000_000, dust in 0u64..1_000) {
        let s = run(PCT, 0, &ops);
        let idx = OwnersIndex::build(&s);
        let res = cascade(&idx, a, amount, dust, 64);
        let kept: u64 = res.kept.values().sum();
        prop_assert_eq!(kept + res.dust_owed + res.in_flight, amount);
    }

    #[test]
    fn embargo_conserva(
        ops in prop::collection::vec(op(), 0..150),
        a in 0u32..4,
        amount in 0u64..10_000_000_000,
        dust in 0u64..1_000,
        deudas in prop::collection::vec(0u128..20_000_000_000, 8),
        hops in 1usize..64,
    ) {
        let s = run(PCT, 0, &ops);
        let idx = OwnersIndex::build(&s);
        let antes: Debts = deudas.iter().enumerate().take(s.len()).filter(|d| *d.1 > 0).map(|(i, &d)| (i as AccountId, d)).collect();
        let mut debts = antes.clone();
        let res = cascade_embargo(&idx, &mut debts, a, amount, dust, hops);
        let kept: u64 = res.kept.values().sum();
        prop_assert_eq!(kept + res.dust_owed + res.in_flight, amount);
        // What was garnished is exactly how much the debt went down, and never more than what was owed.
        for (k, d0) in &antes {
            let d1 = debts.get(k).copied().unwrap_or(0);
            prop_assert!(d1 <= *d0);
            prop_assert_eq!(res.embargoed.get(k).copied().unwrap_or(0), d0 - d1);
        }
        prop_assert!(res.embargoed.keys().all(|k| antes.contains_key(k)));
        prop_assert!(debts.values().all(|&d| d > 0));
    }
}

/// With `own_only`, 0 exchanges with 1 and then 1 with 2: normally 2 gets a slice of 0; with `own_only` it does not.
#[test]
fn own_only_keeps_foreign_shares() {
    for own_only in [false, true] {
        let mut s = st(0, 3);
        s.own_only = own_only;
        s.exchange(0, 1, X_SCALE / 10, X_SCALE / 10).unwrap();
        let before = s.holding(1, 0).w;
        s.exchange(1, 2, X_SCALE / 10, X_SCALE / 10).unwrap();
        assert_eq!(s.holding(2, 0).w == 0, own_only);
        assert_eq!(s.holding(1, 0).w == before, own_only);
        assert!(s.holding(2, 1).w > 0);
        assert!(s.check_invariants().is_ok());
    }
}

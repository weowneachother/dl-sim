//! The step-by-step API: what a game or a page does between months.

use dl_economy::{Economy, Scenario, dl_core::AccountId};

fn economy(reserve: f64) -> Economy {
    let mut sc = Scenario::from_toml(include_str!("../../../scenarios/tuvalu_smoke.toml")).unwrap();
    sc.dl.reserve = reserve;
    Economy::new(sc, 7)
}

/// Measuring only reads: how often it is done does not change what happens.
#[test]
fn measuring_does_not_change_the_economy() {
    let (mut months, mut whole) = (economy(0.0), economy(0.0));
    for _ in 0..3 {
        months.advance_month();
    }
    whole.advance(90);
    assert_eq!((months.day(), whole.day()), (90, 90));
    assert!(months.ledger() == whole.ledger());
}

/// A change takes effect from then on, and leaves the past and the economy without DL as they were.
#[test]
fn slice_changes_between_months() {
    let (mut a, mut b) = (economy(0.0), economy(0.0));
    a.advance_month();
    b.advance_month();
    assert!(a.ledger() == b.ledger());
    b.set_slice(0.05);
    let (x, y) = (a.advance_month(), b.advance_month());
    assert!(x.conserved && y.conserved);
    assert_eq!(x.income_without_dl, y.income_without_dl);
    assert!(y.self_ownership < x.self_ownership, "{} {}", y.self_ownership, x.self_ownership);
}

/// The reserve goes down and never up.
#[test]
fn reserve_only_goes_down() {
    let mut e = economy(0.5);
    let id = e.adults()[0].id;
    let reserve = |e: &Economy, id: AccountId| e.ledger().holding(id, id).r;
    let start = reserve(&e, id);
    e.advance_month();
    e.lower_reserve(0.2);
    let low = reserve(&e, id);
    assert!(low < start);
    e.lower_reserve(0.4);
    assert_eq!(reserve(&e, id), low);
    assert!(e.advance_month().conserved);
}

#[test]
fn government_can_leave() {
    let mut e = economy(0.0);
    assert!(e.advance_month().government_uses);
    e.set_government(false);
    let after = e.advance_month();
    assert!(!after.government_uses && after.volume_share < 1.0);
}

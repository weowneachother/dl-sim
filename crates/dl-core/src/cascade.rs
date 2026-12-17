use std::collections::BTreeMap;

use crate::{AccountId, State, U};

/// Dueños por cuenta: la columna `W[·][j]` sin autopropiedad.
pub struct OwnersIndex {
    owners: Vec<Vec<(AccountId, i64)>>,
}

impl OwnersIndex {
    pub fn build(state: &State) -> Self {
        let n = state.len();
        let mut owners = vec![Vec::new(); n];
        for (i, acc) in state.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                if j as usize != i {
                    owners[j as usize].push((i as AccountId, h.w));
                }
            }
        }
        OwnersIndex { owners }
    }
}

/// Deuda por cuenta para el embargo del flujo (§8c.5 punto 4b), en las mismas unidades que el `amount` de la
/// cascada. Las cuentas sin deuda no aparecen. Ver `State::debts` y Q28 sobre qué unidad se usa.
pub type Debts = BTreeMap<AccountId, u128>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CascadeResult {
    /// Lo que cada cuenta se queda al final (su autopropiedad más los restos del floor).
    pub kept: BTreeMap<AccountId, u64>,
    /// Pagos bajo el umbral de polvo: quedan adeudados (§8b.2), no se mueven en esta ronda.
    pub dust_owed: u64,
    /// Monto aún circulando al agotar `max_hops` (ciclos sin autopropiedad, Q9).
    pub in_flight: u64,
    pub hops: usize,
    /// Deuda pagada por embargo en esta cascada, por deudor (§8c.5 punto 4b). Vacío sin deudas.
    pub embargoed: BTreeMap<AccountId, u128>,
}

/// Reparto de §8b.2: un ingreso `amount` (unidades mínimas del riel) que entra a `A` se reparte
/// según `W[·][A]/U`, y cada pago recibido se vuelve a repartir igual. Los restos del floor quedan
/// con quien reparte. Conserva: `Σ kept + dust_owed + in_flight = amount`.
pub fn cascade(idx: &OwnersIndex, a: AccountId, amount: u64, dust: u64, max_hops: usize) -> CascadeResult {
    cascade_embargo(idx, &mut Debts::new(), a, amount, dust, max_hops)
}

/// Cascada con embargo del flujo (§8c.5 punto 4b, Q28). Si a un dueño `k` le llega su parte `m` y
/// `debts[k] > 0`, se embarga `min(m, debts[k])`: se reparte entre los dueños de `k` en proporción a `W[·][k]`
/// (sin `W[k][k]`) y se descuenta de `debts[k]`. Lo que sobra le llega a `k` y se reparte como siempre.
///
/// - Lo embargado llega a los dueños de `k` como cualquier otra parte, en el salto siguiente: si alguno de ellos
///   también debe, se le embarga igual (cascada de embargos, cuenta saltos contra `max_hops`).
/// - El ingreso propio de `a` (lo que entra a su dirección de distribución) no se embarga: el embargo solo toca
///   lo que una cuenta recibe como dueña.
/// - La deuda baja por todo lo que se embarga (`min(deuda, lo que llega)`): el polvo queda adeudado a los
///   acreedores y los restos del floor del reparto embargado van al mayor dueño de `k` (no quedan con `k`, a
///   diferencia de la cascada normal: si no, una deuda chica con varios dueños no se saldaría nunca).
/// - Si `k` no tiene dueños, no hay a quién redirigir: recibe todo y la deuda no cambia.
///
/// `debts` se actualiza en el lugar y lo pagado queda en `embargoed`. Sin deudas es idéntica a `cascade`.
/// Conserva lo mismo que `cascade`.
pub fn cascade_embargo(
    idx: &OwnersIndex,
    debts: &mut Debts,
    a: AccountId,
    amount: u64,
    dust: u64,
    max_hops: usize,
) -> CascadeResult {
    let mut res = CascadeResult::default();
    // Partes que llegan a una cuenta como dueña (sujetas a embargo). El ingreso inicial de `a` entra aparte.
    let mut arrivals: BTreeMap<AccountId, u64> = BTreeMap::new();
    let mut income: BTreeMap<AccountId, u64> = BTreeMap::new();
    if amount > 0 {
        income.insert(a, amount);
    }
    while !(income.is_empty() && arrivals.is_empty()) && res.hops < max_hops {
        res.hops += 1;
        let mut next: BTreeMap<AccountId, u64> = BTreeMap::new();
        // 1. Embargo: lo que llega a un deudor se redirige a sus dueños hasta saldar la deuda.
        for (k, m) in arrivals {
            let rest = m - embargo(idx, debts, k, m, dust, &mut next, &mut res);
            if rest > 0 {
                *income.entry(k).or_default() += rest;
            }
        }
        // 2. Reparto normal de §8b.2.
        for (i, m) in income {
            let paid = split(&idx.owners[i as usize], m, U as u128, dust, &mut next, &mut res.dust_owed);
            *res.kept.entry(i).or_default() += m - paid;
        }
        income = BTreeMap::new();
        arrivals = next;
    }
    res.in_flight = arrivals.values().sum::<u64>() + income.values().sum::<u64>();
    res
}

/// Embarga hasta `m` de la deuda de `k` y lo reparte entre sus dueños. Devuelve lo redirigido.
fn embargo(
    idx: &OwnersIndex,
    debts: &mut Debts,
    k: AccountId,
    m: u64,
    dust: u64,
    next: &mut BTreeMap<AccountId, u64>,
    res: &mut CascadeResult,
) -> u64 {
    let Some(debt) = debts.get_mut(&k) else { return 0 };
    let owners = &idx.owners[k as usize];
    let owned: u128 = owners.iter().map(|o| o.1 as u128).sum();
    if *debt == 0 || owned == 0 {
        return 0;
    }
    let pay = (*debt).min(m as u128) as u64;
    let mut paid = split(owners, pay, owned, dust, next, &mut res.dust_owed);
    // Restos del floor: al mayor dueño (a igual `w`, el de menor índice), así la deuda baja por todo lo embargado.
    // Sin esto una deuda menor que la cantidad de dueños (p. ej. 1 con tres dueños: floor 0 para todos) no se
    // salda nunca y el embargo queda activo para siempre (hallado con `dl-tx`, NODE_PLAN §9 #1).
    let rest = pay - paid;
    if rest > 0 {
        let &(top, _) = owners.iter().max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0))).expect("owned > 0");
        if rest < dust {
            res.dust_owed += rest;
        } else {
            *next.entry(top).or_default() += rest;
        }
        paid = pay;
    }
    *debt -= paid as u128;
    if *debt == 0 {
        debts.remove(&k);
    }
    if paid > 0 {
        *res.embargoed.entry(k).or_default() += paid as u128;
    }
    paid
}

/// Reparte `m` entre `owners` según `w / denom` con floor. Las partes bajo `dust` quedan adeudadas.
/// Devuelve el total repartido (el resto del floor queda con quien reparte).
fn split(
    owners: &[(AccountId, i64)],
    m: u64,
    denom: u128,
    dust: u64,
    next: &mut BTreeMap<AccountId, u64>,
    dust_owed: &mut u64,
) -> u64 {
    let mut paid = 0u64;
    for &(k, w) in owners {
        // m ≤ ~10¹⁰ (rieles en sats), w ≤ 10⁸: u128 evita desbordes con montos grandes.
        let share = (m as u128 * w as u128 / denom) as u64;
        if share == 0 {
            continue;
        }
        paid += share;
        if share < dust {
            *dust_owed += share;
        } else {
            *next.entry(k).or_default() += share;
        }
    }
    paid
}

use std::collections::{BTreeMap, BTreeSet};

use crate::{U, X_SCALE};

/// Índice interno de una cuenta: su orden de creación. Determinista, así que es igual en todos los nodos.
pub type AccountId = u32;
/// Hash o llave de 32 bytes.
pub type Bytes32 = [u8; 32];

/// Tenencia de `i` en la cuenta `j`: total económico `w`, parte avalada `we` (§4.4), parte
/// stakeada `s` (§6) y reserva `r` (§3.4, solo en la autopropiedad), con `0 ≤ s + r ≤ we ≤ w`.
/// Lo stakeado y lo reservado quedan congelados: no entran al intercambio ni a la donación.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    pub w: i64,
    pub we: i64,
    pub s: i64,
    pub r: i64,
}

impl Holding {
    fn free_w(&self) -> i64 {
        self.w - self.s - self.r
    }
    fn free_we(&self) -> i64 {
        self.we - self.s - self.r
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    /// Cartera dispersa `j → (W, W_e)`. Nunca guarda entradas con `w == 0`.
    pub holdings: BTreeMap<AccountId, Holding>,
    pub activated: bool,
    /// Identidad y llaves, evasiones y direcciones (§3.3b, §8b.1, §8c.5). Vacío en las cuentas del simulador.
    pub meta: crate::identity::Meta,
}

/// Constantes de consenso que el simulador barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Mínimo forzado de §4.2, en escala `X_SCALE`.
    pub x_min: i64,
    /// Experimental (no decidido): umbral de polvo θ. Un intercambio no mueve porciones < θ y,
    /// si dejaría un resto libre < θ, mueve la entrada libre completa. 0 = sin umbral.
    pub dust_min: i64,
    /// Q20: `x_min` solo en el primer intercambio de cada par. `false` = mínimo por transacción (para comparar).
    pub min_per_relation: bool,
    /// Tope de la reserva de autopropiedad que una cuenta puede fijar al crearse (§3.4), en unidades.
    pub reserve_max: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnknownAccount(AccountId),
    UnknownId(Bytes32),
    DuplicateId(Bytes32),
    BadInvoice(&'static str),
    SameAccount,
    FractionOutOfRange(i64),
    NonPositiveAmount(i64),
    InsufficientHolding { have: i64, want: i64 },
    ReserveOutOfRange(i64),
    AlreadySlashed,
    /// `DELEGATE` / `REVOKE_DELEGATE` inválida (§3.3c).
    BadDelegate(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Violation {
    Conservation { account: AccountId, sum: i64 },
    EndorsedExceedsTotal { holder: AccountId, of: AccountId },
    StakeExceedsEndorsed { holder: AccountId, of: AccountId },
    NonPositive { holder: AccountId, of: AccountId },
    DanglingReference { holder: AccountId, of: AccountId },
    BadRelation { lo: AccountId, hi: AccountId },
    ReserveOutsideSelf { holder: AccountId, of: AccountId },
}

/// Alcancía de una relación (Q21): `x` adeudado y aún no transferido, en escala `X_SCALE`.
/// `owed[0]` lo debe la cuenta menor a la mayor; `owed[1]`, al revés.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relation {
    pub owed: [i64; 2],
}

/// Qué cambió desde el último `take_dirty` (para escribir solo esas hojas del SMT, NODE_PLAN §4). Es un
/// superconjunto: marcar algo que no cambió solo reescribe la misma hoja. No participa de la igualdad de estados.
#[derive(Clone, Debug, Default)]
pub struct Dirty {
    pub accounts: BTreeSet<AccountId>,
    pub holdings: BTreeSet<(AccountId, AccountId)>,
    pub relations: BTreeSet<(AccountId, AccountId)>,
    pub deals: BTreeSet<Bytes32>,
    pub binds: BTreeSet<(AccountId, u32, Vec<u8>)>,
    pub unbonding: BTreeSet<(u64, AccountId, AccountId)>,
    pub slashed: BTreeSet<(AccountId, u64)>,
    pub slashed_ck: BTreeSet<(AccountId, u64)>,
    /// Slots de delegación `(cuenta, slot)` (§3.3c).
    pub delegs: BTreeSet<(AccountId, u8)>,
}

impl PartialEq for Dirty {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Dirty {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub params: Params,
    /// Bloques por época (§3.3): 2016 en mainnet; las devnets usan épocas cortas.
    pub epoch_len: u64,
    pub accounts: Vec<Account>,
    /// Pares `(menor, mayor)` que ya hicieron su primer `EXCHANGE`, con su alcancía (Q21).
    pub relations: BTreeMap<(AccountId, AccountId), Relation>,
    /// `id` público (hash de la llave de creación) → índice. Solo cuentas creadas con llave.
    pub by_id: BTreeMap<Bytes32, AccountId>,
    /// Negocios con `deal_ref` (§4.1), para verificar `EVASION_PROOF` (§8c.3).
    pub deals: BTreeMap<Bytes32, crate::identity::Deal>,
    /// `UNSTAKE` diferido (§6): `(altura de liberación, cuenta, of) → n`. Sigue bloqueado (y slasheable) hasta liberarse.
    pub unbonding: BTreeMap<(u64, AccountId, AccountId), i64>,
    /// Dobles firmas ya castigadas `(productor, altura)`: una sanción por equivocación.
    pub slashed: BTreeSet<(AccountId, u64)>,
    /// Dobles firmas de checkpoint BLS ya castigadas `(miembro, altura del checkpoint)` (§8b.6). Registro aparte
    /// del de bloques: una equivocación de checkpoint y una de bloque a la misma altura son faltas distintas.
    pub slashed_ck: BTreeSet<(AccountId, u64)>,
    pub dirty: Dirty,
}

impl State {
    /// Génesis: una sola cuenta activada (id 0), dueña del 100% de sí misma (§3.3).
    pub fn new(params: Params) -> Self {
        assert!((0..=X_SCALE).contains(&params.x_min), "x_min fuera de [0, 1]");
        let mut s = State {
            params,
            epoch_len: crate::EPOCH,
            accounts: Vec::new(),
            relations: BTreeMap::new(),
            by_id: BTreeMap::new(),
            deals: BTreeMap::new(),
            unbonding: BTreeMap::new(),
            slashed: BTreeSet::new(),
            slashed_ck: BTreeSet::new(),
            dirty: Dirty::default(),
        };
        let g = s.create_account();
        s.accounts[g as usize].activated = true;
        s
    }

    /// Cuenta nueva: nace con `U` unidades de sí misma, sin activar y sin reserva.
    pub fn create_account(&mut self) -> AccountId {
        self.create_account_with_reserve(0).expect("reserva 0 siempre es válida")
    }

    /// Cuenta nueva que congela `reserve` unidades de su autopropiedad para siempre (§3.4).
    pub fn create_account_with_reserve(&mut self, reserve: i64) -> Result<AccountId, Error> {
        if !(0..=self.params.reserve_max.min(U)).contains(&reserve) {
            return Err(Error::ReserveOutOfRange(reserve));
        }
        let id = self.accounts.len() as AccountId;
        let mut holdings = BTreeMap::new();
        holdings.insert(id, Holding { w: U, we: U, s: 0, r: reserve });
        self.accounts.push(Account { holdings, ..Default::default() });
        self.dirty.accounts.insert(id);
        self.dirty.holdings.insert((id, id));
        Ok(id)
    }

    /// La reserva solo puede bajar: lo liberado vuelve a la parte libre de la autopropiedad.
    pub fn lower_reserve(&mut self, id: AccountId, new_reserve: i64) -> Result<(), Error> {
        self.check_id(id)?;
        // Sin autopropiedad no hay reserva (una reserva > 0 impide que la entrada desaparezca).
        let cur = self.holding(id, id).r;
        if !(0..=cur).contains(&new_reserve) {
            return Err(Error::ReserveOutOfRange(new_reserve));
        }
        if let Some(h) = self.accounts[id as usize].holdings.get_mut(&id) {
            h.r = new_reserve;
            self.dirty.holdings.insert((id, id));
        }
        Ok(())
    }

    /// Devuelve y limpia el registro de cambios.
    pub fn take_dirty(&mut self) -> Dirty {
        std::mem::take(&mut self.dirty)
    }

    pub fn len(&self) -> usize {
        self.accounts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }

    pub fn holding(&self, holder: AccountId, of: AccountId) -> Holding {
        self.accounts
            .get(holder as usize)
            .and_then(|a| a.holdings.get(&of).copied())
            .unwrap_or_default()
    }

    pub fn is_activated(&self, id: AccountId) -> bool {
        self.accounts.get(id as usize).is_some_and(|a| a.activated)
    }

    /// Entradas no nulas de toda la matriz.
    pub fn nnz(&self) -> usize {
        self.accounts.iter().map(|a| a.holdings.len()).sum()
    }

    pub(crate) fn check_id(&self, id: AccountId) -> Result<(), Error> {
        if (id as usize) < self.accounts.len() { Ok(()) } else { Err(Error::UnknownAccount(id)) }
    }

    /// `EXCHANGE(A, B, x_a, x_b)` (§4.1–§4.2). Devuelve el número de entradas tocadas (para `k` del vsize).
    pub fn exchange(&mut self, a: AccountId, b: AccountId, x_a: i64, x_b: i64) -> Result<usize, Error> {
        self.check_id(a)?;
        self.check_id(b)?;
        if a == b {
            return Err(Error::SameAccount);
        }
        for x in [x_a, x_b] {
            if !(0..=X_SCALE).contains(&x) {
                return Err(Error::FractionOutOfRange(x));
            }
        }
        let key = (a.min(b), a.max(b));
        let new_relation = !self.relations.contains_key(&key);
        let x_min = if new_relation || !self.params.min_per_relation { self.params.x_min } else { 0 };
        let (ia, ib) = if a < b { (0, 1) } else { (1, 0) };
        let mut rel = self.relations.get(&key).copied().unwrap_or_default();
        rel.owed[ia] = (rel.owed[ia] + x_a.max(x_min)).min(X_SCALE);
        rel.owed[ib] = (rel.owed[ib] + x_b.max(x_min)).min(X_SCALE);

        // Alcancía (Q21): cada lado transfiere lo acumulado solo cuando alcanza para mover al menos
        // una porción de `θ` (o 1 unidad si θ = 0) de su mayor tenencia libre; si no, queda adeudado.
        // Ambas carteras se toman antes del intercambio.
        let dust = self.params.dust_min;
        let ha = &self.accounts[a as usize].holdings;
        let hb = &self.accounts[b as usize].holdings;
        let out_a = if settles(ha, rel.owed[ia], dust) { take_fraction(ha, std::mem::take(&mut rel.owed[ia]), dust) } else { Vec::new() };
        let out_b = if settles(hb, rel.owed[ib], dust) { take_fraction(hb, std::mem::take(&mut rel.owed[ib]), dust) } else { Vec::new() };
        self.relations.insert(key, rel);
        self.dirty.relations.insert(key);
        let touched = out_a.len() + out_b.len();

        self.apply_out(a, &out_a);
        self.apply_out(b, &out_b);
        self.apply_in_endorsed(b, &out_a);
        self.apply_in_endorsed(a, &out_b);

        // Activación por aval (§3.3).
        if self.accounts[a as usize].activated || self.accounts[b as usize].activated {
            for x in [a, b] {
                if !self.accounts[x as usize].activated {
                    self.accounts[x as usize].activated = true;
                    self.dirty.accounts.insert(x);
                }
            }
        }
        Ok(touched)
    }

    /// `DONATE(A → C, j, n)` (§4.3–§4.4): C recibe solo `W`; A reduce `W` y `W_e` en proporción.
    pub fn donate(&mut self, from: AccountId, to: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(from)?;
        self.check_id(to)?;
        self.check_id(of)?;
        if from == to {
            return Err(Error::SameAccount);
        }
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(from, of);
        if h.free_w() < n {
            return Err(Error::InsufficientHolding { have: h.free_w(), want: n });
        }
        // n·we ≤ 10¹⁶: cabe en i64. El resto del floor queda avalado con quien dona.
        let d_we = n * h.free_we() / h.free_w();
        self.apply_out(from, &[(of, Holding { w: n, we: d_we, s: 0, r: 0 })]);
        let e = self.accounts[to as usize].holdings.entry(of).or_default();
        e.w += n;
        self.dirty.holdings.insert((to, of));
        Ok(())
    }

    /// `STAKE`: bloquea `n` unidades avaladas y libres de la tenencia en `of`.
    pub fn stake(&mut self, id: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(id, of);
        if h.free_we() < n {
            return Err(Error::InsufficientHolding { have: h.free_we(), want: n });
        }
        self.accounts[id as usize].holdings.get_mut(&of).expect("tenencia existente").s += n;
        self.dirty.holdings.insert((id, of));
        Ok(())
    }

    /// Libera `n` unidades stakeadas en el acto. La cadena no la usa directo: pasa por `request_unstake` (§6).
    pub fn unstake(&mut self, id: AccountId, of: AccountId, n: i64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let h = self.holding(id, of);
        if h.s < n {
            return Err(Error::InsufficientHolding { have: h.s, want: n });
        }
        self.accounts[id as usize].holdings.get_mut(&of).expect("tenencia existente").s -= n;
        self.dirty.holdings.insert((id, of));
        Ok(())
    }

    /// Stake ya comprometido en `UNSTAKE` pendientes de `(id, of)`.
    pub fn unbonding_of(&self, id: AccountId, of: AccountId) -> i64 {
        self.unbonding.iter().filter(|(k, _)| k.1 == id && k.2 == of).map(|(_, n)| n).sum()
    }

    /// `UNSTAKE` diferido (§6): lo pedido sigue bloqueado una época completa y se libera en `height + epoch_len`.
    pub fn request_unstake(&mut self, id: AccountId, of: AccountId, n: i64, height: u64) -> Result<(), Error> {
        self.check_id(id)?;
        if n <= 0 {
            return Err(Error::NonPositiveAmount(n));
        }
        let free = self.holding(id, of).s - self.unbonding_of(id, of);
        if free < n {
            return Err(Error::InsufficientHolding { have: free, want: n });
        }
        let key = (height + self.epoch_len, id, of);
        *self.unbonding.entry(key).or_default() += n;
        self.dirty.unbonding.insert(key);
        Ok(())
    }

    /// Libera los `UNSTAKE` que vencen hasta `height` inclusive. Si un slashing ya se llevó el stake, libera lo que quede.
    pub fn release_unstakes(&mut self, height: u64) {
        let due: Vec<_> = self.unbonding.range(..(height + 1, 0, 0)).map(|(k, n)| (*k, *n)).collect();
        for (k, n) in due {
            self.unbonding.remove(&k);
            self.dirty.unbonding.insert(k);
            let n = n.min(self.holding(k.1, k.2).s);
            if n > 0 {
                self.unstake(k.1, k.2, n).expect("acotado por S");
            }
        }
    }

    /// Slashing por doble firma de bloque (§6): todo lo stakeado por `producer` va a `to`, una vez por
    /// `(productor, altura)`.
    pub fn slash_equivocation(&mut self, producer: AccountId, height: u64, to: AccountId) -> Result<i64, Error> {
        self.slash_once(producer, height, to, false)
    }

    /// Slashing por doble firma de checkpoint BLS (§8b.6): el mismo castigo que `slash_equivocation`, una vez por
    /// `(miembro, altura del checkpoint)`.
    pub fn slash_ck_equivocation(&mut self, signer: AccountId, height: u64, to: AccountId) -> Result<i64, Error> {
        self.slash_once(signer, height, to, true)
    }

    fn slash_once(&mut self, bad: AccountId, height: u64, to: AccountId, ck: bool) -> Result<i64, Error> {
        self.check_id(bad)?;
        let done = if ck { &self.slashed_ck } else { &self.slashed };
        if done.contains(&(bad, height)) {
            return Err(Error::AlreadySlashed);
        }
        let n = self.slash(bad, to)?;
        if ck {
            self.slashed_ck.insert((bad, height));
            self.dirty.slashed_ck.insert((bad, height));
        } else {
            self.slashed.insert((bad, height));
            self.dirty.slashed.insert((bad, height));
        }
        // Lo que estaba saliendo también era stake: se fue con el slashing.
        let pending: Vec<_> = self.unbonding.keys().filter(|k| k.1 == bad).copied().collect();
        for k in pending {
            self.unbonding.remove(&k);
            self.dirty.unbonding.insert(k);
        }
        Ok(n)
    }

    /// Slashing (§6): todo lo stakeado por `id` pasa como donación (no avalada) a `to`.
    /// Devuelve las unidades movidas.
    pub fn slash(&mut self, id: AccountId, to: AccountId) -> Result<i64, Error> {
        self.check_id(id)?;
        self.check_id(to)?;
        if id == to {
            return Err(Error::SameAccount);
        }
        let out: Vec<_> = self.accounts[id as usize]
            .holdings
            .iter()
            .filter(|(_, h)| h.s > 0)
            .map(|(&j, h)| (j, Holding { w: h.s, we: h.s, s: h.s, r: 0 }))
            .collect();
        self.apply_out(id, &out);
        let to_h = &mut self.accounts[to as usize].holdings;
        for &(j, d) in &out {
            to_h.entry(j).or_default().w += d.w;
            self.dirty.holdings.insert((to, j));
        }
        Ok(out.iter().map(|(_, d)| d.w).sum())
    }

    pub(crate) fn apply_out(&mut self, id: AccountId, out: &[(AccountId, Holding)]) {
        let holdings = &mut self.accounts[id as usize].holdings;
        for &(j, d) in out {
            self.dirty.holdings.insert((id, j));
            let h = holdings.get_mut(&j).expect("salida de una tenencia existente");
            h.w -= d.w;
            h.we -= d.we;
            h.s -= d.s;
            if h.w == 0 {
                holdings.remove(&j);
            }
        }
    }

    /// Lo recibido por intercambio entra completo a `W` y `W_e`.
    fn apply_in_endorsed(&mut self, id: AccountId, incoming: &[(AccountId, Holding)]) {
        let holdings = &mut self.accounts[id as usize].holdings;
        for &(j, d) in incoming {
            self.dirty.holdings.insert((id, j));
            let h = holdings.entry(j).or_default();
            h.w += d.w;
            h.we += d.w;
        }
    }

    /// Invariantes de consenso: `Σᵢ W[i][j] = U`, `0 ≤ S ≤ W_e ≤ W`, `W > 0` en cada entrada guardada.
    pub fn check_invariants(&self) -> Result<(), Violation> {
        let n = self.accounts.len();
        let mut col = vec![0i64; n];
        for (i, acc) in self.accounts.iter().enumerate() {
            let holder = i as AccountId;
            for (&j, h) in &acc.holdings {
                if (j as usize) >= n {
                    return Err(Violation::DanglingReference { holder, of: j });
                }
                if h.w <= 0 || h.s < 0 {
                    return Err(Violation::NonPositive { holder, of: j });
                }
                if h.r < 0 || (h.r > 0 && j as usize != i) {
                    return Err(Violation::ReserveOutsideSelf { holder, of: j });
                }
                if h.we > h.w || h.s + h.r > h.we {
                    return Err(Violation::EndorsedExceedsTotal { holder, of: j });
                }
                col[j as usize] += h.w;
            }
        }
        for (&(lo, hi), r) in &self.relations {
            if lo >= hi || (hi as usize) >= n || r.owed.iter().any(|o| !(0..=X_SCALE).contains(o)) {
                return Err(Violation::BadRelation { lo, hi });
            }
        }
        match col.iter().position(|&s| s != U) {
            Some(j) => Err(Violation::Conservation { account: j as AccountId, sum: col[j] }),
            None => Ok(()),
        }
    }
}

/// ¿Alcanza `x` para mover al menos una porción válida de la mayor tenencia libre?
fn settles(holdings: &BTreeMap<AccountId, Holding>, x: i64, dust: i64) -> bool {
    let max_free = holdings.values().map(Holding::free_w).max().unwrap_or(0);
    x > 0 && x * max_free / X_SCALE >= dust.max(1)
}

/// Fracción `x` de la parte libre (`W − S`) de cada entrada, con floor; el resto queda con quien da.
/// `W_e` baja en la misma fracción de su parte libre: `⌊x·W⌋ − ⌊x·W_e⌋ ≤ W − W_e`, así que `W_e ≤ W` se mantiene.
fn take_fraction(holdings: &BTreeMap<AccountId, Holding>, x: i64, dust: i64) -> Vec<(AccountId, Holding)> {
    holdings
        .iter()
        .filter_map(|(&j, h)| {
            let w = x * h.free_w() / X_SCALE;
            if w == 0 || w < dust {
                return None;
            }
            if h.free_w() - w < dust {
                return Some((j, Holding { w: h.free_w(), we: h.free_we(), s: 0, r: 0 }));
            }
            Some((j, Holding { w, we: x * h.free_we() / X_SCALE, s: 0, r: 0 }))
        })
        .collect()
}

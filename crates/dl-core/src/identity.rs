//! Identidad, llaves, direcciones declaradas, evasiones y multa (DESIGN.md §3.3b, §8b.1, §8c.2–§8c.5).
//!
//! Sin criptografía: aquí solo se guarda y se valida contra el estado. Firmas y hashes van en `dl-tx`.

use std::collections::BTreeMap;

use crate::{AccountId, Bytes32, Error, Holding, State};

/// Bloques por época en mainnet (§3.3). La cadena usa `State::epoch_len`.
pub const EPOCH: u64 = 2016;
/// Épocas que una evasión probada queda activa para la reputación (§8c.5).
pub const EVASION_EPOCHS: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindKind {
    /// Dirección de venta: `pay_to` válida de la factura DL.
    Sale,
    /// Dirección de distribución: lo que entra se reparte según `W[·][A]`.
    Dist,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bind {
    pub kind: BindKind,
    pub added: u64,
    /// Altura del `UNBIND`. Sigue contando como declarada una época más (§8c.2).
    pub removed: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meta {
    /// `id` público = hash de la llave de creación; fijo para siempre.
    pub id: Bytes32,
    /// Llave Schnorr vigente (x-only, BIP340).
    pub key: Bytes32,
    /// Próximo nonce esperado de las tx que esta cuenta paga.
    pub nonce: u64,
    /// Alturas de cada `ROTATE_KEY`, públicas (§3.3b).
    pub rotations: Vec<u64>,
    /// Llaves anteriores, en orden: una doble firma con una llave ya rotada sigue siendo prueba (§6).
    pub old_keys: Vec<Bytes32>,
    /// Alturas de cada evasión probada; el registro es permanente (§8c.5).
    pub evasions: Vec<u64>,
    /// Multa impaga, en unidades de valor (§8c.5 punto 4).
    pub debt: u128,
    /// `(riel, dirección) → declaración`.
    pub binds: BTreeMap<(u32, Vec<u8>), Bind>,
    /// Llave BLS de checkpoint registrada con `STAKE` (§8b.6).
    pub bls: Option<[u8; 48]>,
    /// Slots de llaves delegadas (§3.3c), cada uno con su hoja `deleg/{id}/{slot}`.
    pub delegs: BTreeMap<u8, crate::Deleg>,
}

/// Un negocio con `deal_ref`: quiénes lo firmaron y a qué altura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deal {
    pub a: AccountId,
    pub b: AccountId,
    pub height: u64,
    /// Una denuncia por `deal_ref` (§8c.3).
    pub reported: bool,
}

/// Resultado de cobrar una multa.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FineOutcome {
    /// Valor cobrado en esta llamada.
    pub collected: u128,
    /// Deuda que queda.
    pub debt: u128,
    /// Unidades entregadas: `(receptor, cuenta j, n)`.
    pub transfers: Vec<(AccountId, AccountId, i64)>,
}

impl State {
    /// Cuenta con identidad. Que `id = H(key)` lo verifica `dl-tx`.
    pub fn create_keyed(&mut self, id: Bytes32, key: Bytes32, reserve: i64) -> Result<AccountId, Error> {
        if self.by_id.contains_key(&id) {
            return Err(Error::DuplicateId(id));
        }
        let a = self.create_account_with_reserve(reserve)?;
        self.accounts[a as usize].meta = Meta { id, key, ..Default::default() };
        self.by_id.insert(id, a);
        self.dirty.accounts.insert(a);
        Ok(a)
    }

    pub fn lookup(&self, id: &Bytes32) -> Result<AccountId, Error> {
        self.by_id.get(id).copied().ok_or(Error::UnknownId(*id))
    }

    pub fn meta(&self, a: AccountId) -> &Meta {
        &self.accounts[a as usize].meta
    }

    pub fn meta_mut(&mut self, a: AccountId) -> &mut Meta {
        self.dirty.accounts.insert(a);
        &mut self.accounts[a as usize].meta
    }

    /// `ROTATE_KEY` (§3.3b): efecto inmediato; la altura queda en el historial público. Revoca todas las
    /// delegaciones (§3.3c): quien compra la cuenta no hereda los agentes del vendedor.
    pub fn rotate_key(&mut self, a: AccountId, new_key: Bytes32, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        self.revoke_all_delegates(a);
        let m = self.meta_mut(a);
        let old = std::mem::replace(&mut m.key, new_key);
        m.old_keys.push(old);
        m.rotations.push(height);
        Ok(())
    }

    /// `BIND` (§8b.1): declarar o re-declarar una dirección. Rige desde este bloque.
    pub fn bind(&mut self, a: AccountId, rail: u32, addr: Vec<u8>, kind: BindKind, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        self.dirty.binds.insert((a, rail, addr.clone()));
        self.meta_mut(a).binds.insert((rail, addr), Bind { kind, added: height, removed: None });
        Ok(())
    }

    /// `UNBIND`: la dirección sigue valiendo una época (§8c.2), para que nadie la quite justo antes de un cobro.
    pub fn unbind(&mut self, a: AccountId, rail: u32, addr: &[u8], height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        match self.accounts[a as usize].meta.binds.get_mut(&(rail, addr.to_vec())) {
            Some(b) if b.removed.is_none() => {
                b.removed = Some(height);
                self.dirty.binds.insert((a, rail, addr.to_vec()));
                Ok(())
            }
            _ => Err(Error::BadInvoice("dirección no declarada")),
        }
    }

    /// ¿`addr` era dirección de venta declarada de `a` a esa altura?
    pub fn is_declared_sale(&self, a: AccountId, rail: u32, addr: &[u8], height: u64) -> bool {
        self.meta(a).binds.get(&(rail, addr.to_vec())).is_some_and(|b| {
            b.kind == BindKind::Sale && b.added <= height && b.removed.is_none_or(|r| height < r + self.epoch_len)
        })
    }

    /// ¿`a` tenía alguna dirección de distribución declarada en ese riel a esa altura? (§8b.1). Misma ventana que
    /// las de venta: un `UNBIND` sigue valiendo una época.
    pub fn has_dist_bind(&self, a: AccountId, rail: u32, height: u64) -> bool {
        self.meta(a).binds.iter().any(|((r, _), b)| {
            *r == rail
                && b.kind == BindKind::Dist
                && b.added <= height
                && b.removed.is_none_or(|x| height < x + self.epoch_len)
        })
    }

    /// Registra el `deal_ref` de un `EXCHANGE`. Varios intercambios del mismo negocio comparten `deal_ref`:
    /// vale el primero.
    pub fn record_deal(&mut self, deal_ref: Bytes32, a: AccountId, b: AccountId, height: u64) {
        if !self.deals.contains_key(&deal_ref) {
            self.deals.insert(deal_ref, Deal { a, b, height, reported: false });
            self.dirty.deals.insert(deal_ref);
        }
    }

    /// `EVASION_PROOF` (§8c.3) sobre los campos ya decodificados de la factura. Devuelve la cuenta vendedora.
    /// El hash `deal_ref = H(factura)` lo calcula `dl-tx`.
    pub fn prove_evasion(
        &mut self,
        deal_ref: Bytes32,
        seller: AccountId,
        buyer: AccountId,
        rail: u32,
        pay_to: &[u8],
        height: u64,
    ) -> Result<AccountId, Error> {
        let deal = *self.deals.get(&deal_ref).ok_or(Error::BadInvoice("deal_ref sin EXCHANGE"))?;
        if deal.reported {
            return Err(Error::BadInvoice("ya denunciada"));
        }
        if (seller, buyer) != (deal.a, deal.b) && (seller, buyer) != (deal.b, deal.a) {
            return Err(Error::BadInvoice("la factura no nombra a quienes firmaron"));
        }
        if self.is_declared_sale(seller, rail, pay_to, deal.height) {
            return Err(Error::BadInvoice("pay_to declarada"));
        }
        self.deals.get_mut(&deal_ref).expect("existe").reported = true;
        self.dirty.deals.insert(deal_ref);
        self.meta_mut(seller).evasions.push(height);
        Ok(seller)
    }

    /// Evasiones activas a esa altura (§8c.5 punto 5). Con deuda impaga, al menos una.
    pub fn active_evasions(&self, a: AccountId, height: u64) -> u32 {
        let m = self.meta(a);
        let n = m.evasions.iter().filter(|&&h| h <= height && height < h + EVASION_EPOCHS * self.epoch_len).count() as u32;
        if m.debt > 0 { n.max(1) } else { n }
    }

    /// Deudas vigentes para el embargo del flujo (§8c.5 punto 4b): una sola deuda por cuenta, en las unidades de
    /// valor de `Meta::debt` (Q28). Solo cuentas con deuda.
    pub fn debts(&self) -> crate::Debts {
        self.accounts
            .iter()
            .enumerate()
            .filter(|(_, acc)| acc.meta.debt > 0)
            .map(|(i, acc)| (i as AccountId, acc.meta.debt))
            .collect()
    }

    /// Descuenta de `Meta::debt` lo pagado por embargo en una cascada (`CascadeResult::embargoed`).
    pub fn settle_embargo(&mut self, embargoed: &BTreeMap<AccountId, u128>) {
        for (&a, &paid) in embargoed {
            let m = self.meta_mut(a);
            m.debt = m.debt.saturating_sub(paid);
        }
    }

    /// Embargo del flujo aplicado al estado (§8c.5 punto 4b, Q28): cascada de un ingreso `amount` que entra a la
    /// dirección de distribución de `a`, con las deudas vigentes (`debts`), y descuento de lo embargado en
    /// `Meta::debt` (`settle_embargo`). Devuelve lo embargado por deudor. Sin deudas no recorre nada y devuelve
    /// vacío: el resultado no depende del grafo de dueños (determinista y barato en el caso normal).
    ///
    /// Deuda única por cuenta comparada 1:1 con `amount` (Q28, sin conversión por riel).
    pub fn apply_embargo(&mut self, a: AccountId, amount: u64, dust: u64, max_hops: usize) -> BTreeMap<AccountId, u128> {
        let mut debts = self.debts();
        if debts.is_empty() || amount == 0 {
            return BTreeMap::new();
        }
        let idx = crate::OwnersIndex::build(self);
        let res = crate::cascade_embargo(&idx, &mut debts, a, amount, dust, max_hops);
        self.settle_embargo(&res.embargoed);
        res.embargoed
    }

    /// Cobra `value` (más la deuda previa) de la cartera de `a` (§8c.5): primero tenencias de otras cuentas,
    /// luego autopropiedad, a `price(j)` de valor por unidad. De cada entrada, 10% al denunciante y 90% a los
    /// dueños de `a` en proporción a `W[·][a]` (los restos del floor, al denunciante). Todo llega como
    /// donación no avalada (§4.4). Lo que no alcanza queda como deuda.
    pub fn collect_fine(
        &mut self,
        a: AccountId,
        reporter: AccountId,
        value: u128,
        price: impl Fn(AccountId) -> u128,
    ) -> Result<FineOutcome, Error> {
        self.check_id(a)?;
        self.check_id(reporter)?;
        if a == reporter {
            return Err(Error::SameAccount);
        }
        let mut debt = self.meta(a).debt + value;
        // Dueños de `a` antes del cobro: la restitución va a quienes no recibieron.
        let owners: Vec<(AccountId, i64)> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|&(i, _)| i as AccountId != a)
            .filter_map(|(i, acc)| acc.holdings.get(&a).map(|h| (i as AccountId, h.w)))
            .collect();
        let owned: i64 = owners.iter().map(|o| o.1).sum();
        let order: Vec<AccountId> = {
            let h = &self.accounts[a as usize].holdings;
            h.keys().copied().filter(|&j| j != a).chain(h.contains_key(&a).then_some(a)).collect()
        };
        let mut out = FineOutcome::default();
        let mut collected = 0u128;
        for j in order {
            if debt == 0 {
                break;
            }
            let p = price(j);
            let h = self.holding(a, j);
            let free = h.w - h.s - h.r;
            if p == 0 || free <= 0 {
                continue;
            }
            let units = (debt.div_ceil(p)).min(free as u128) as i64;
            let paid = (units as u128 * p).min(debt);
            debt -= paid;
            collected += paid;
            let d_we = (units as i128 * (h.we - h.s - h.r) as i128 / free as i128) as i64;
            self.apply_out(a, &[(j, Holding { w: units, we: d_we, s: 0, r: 0 })]);
            let to_owners = if owned > 0 { units - units / 10 } else { 0 };
            let mut given = 0i64;
            for &(i, w) in &owners {
                let n = (to_owners as i128 * w as i128 / owned as i128) as i64;
                if n > 0 {
                    self.accounts[i as usize].holdings.entry(j).or_default().w += n;
                    self.dirty.holdings.insert((i, j));
                    out.transfers.push((i, j, n));
                    given += n;
                }
            }
            let rest = units - given;
            if rest > 0 {
                self.accounts[reporter as usize].holdings.entry(j).or_default().w += rest;
                self.dirty.holdings.insert((reporter, j));
                out.transfers.push((reporter, j, rest));
            }
        }
        self.meta_mut(a).debt = debt;
        out.collected = collected;
        out.debt = debt;
        Ok(out)
    }
}

/// Reputación efectiva `r · γ^activas` con `γ = 1/2` (§8c.5).
pub fn effective_rep(r: crate::Rep, active: u32) -> crate::Rep {
    if active >= 64 { 0 } else { r >> active }
}

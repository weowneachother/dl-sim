//! Llaves delegadas para agentes (DESIGN.md §3.3c, Q31): la llave maestra autoriza hasta `D_MAX` llaves con
//! límites que valida el consenso. Aquí solo se guardan y se validan contra el estado; firmas, máscara de tipos y
//! cálculo del tope por tx van en `dl-tx`.

use crate::{AccountId, Bytes32, Error, State, X_SCALE};

/// Slots por cuenta (`slot ∈ [1, D_MAX]`; el 0 es la llave maestra en el vector `auth`).
pub const D_MAX: u8 = 8;
/// Largo máximo de la lista de contrapartes `to`.
pub const TO_MAX: usize = 16;
/// Vencimiento máximo, en épocas desde la altura del `DELEGATE` (~1 año con épocas de 2016 bloques).
pub const E_MAX: u64 = 26;

/// Bits de `kinds`: lo que una delegada puede firmar.
pub mod kinds {
    pub const EXCHANGE: u8 = 1;
    pub const DONATE: u8 = 2;
    /// Solo como `payer` de un `CREATE_ACCOUNT`.
    pub const CREATE_ACCOUNT: u8 = 4;
    /// `EVASION_PROOF`, `SLASH_PROOF`, `CK_SLASH_PROOF` como `payer`.
    pub const PROOF: u8 = 8;
    pub const ALL: u8 = EXCHANGE | DONATE | CREATE_ACCOUNT | PROOF;
}

/// Delegación vigente de un slot, con sus contadores de la época.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// Llave Schnorr BIP340 (x-only) del agente.
    pub key: Bytes32,
    pub kinds: u8,
    /// Tope de lo que la cuenta entrega por época por firmas de esta delegada, en escala `X_SCALE`.
    pub cap_x: i64,
    /// Contrapartes permitidas, en orden estricto creciente; `None` = cualquiera.
    pub to: Option<Vec<Bytes32>>,
    /// Reservados: deben valer 0 en v1 (la delegada no firma `deal_ref`).
    pub max_deals: u16,
    pub deal_cap: u64,
    /// Altura de vencimiento: vale mientras `altura ≤ expires`.
    pub expires: u64,
    /// Época de los contadores; si la del bloque es otra, se reinician.
    pub epoch: u64,
    pub used_x: i64,
    pub used_deals: u16,
}

/// Slot de delegación. El nonce sobrevive a la revocación y a la re-delegación (anti-replay); `grant = None` es un
/// slot revocado.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deleg {
    pub nonce: u64,
    pub grant: Option<Grant>,
}

impl State {
    /// Slot `k` de `a`, si alguna vez se usó.
    pub fn deleg(&self, a: AccountId, k: u8) -> Option<&Deleg> {
        self.accounts.get(a as usize)?.meta.delegs.get(&k)
    }

    /// Slot `k` de `a` para escribir (lo crea vacío); marca su hoja.
    pub fn deleg_mut(&mut self, a: AccountId, k: u8) -> &mut Deleg {
        self.dirty.delegs.insert((a, k));
        self.accounts[a as usize].meta.delegs.entry(k).or_default()
    }

    /// Delegación vigente (no revocada; el vencimiento lo mira quien conoce la altura).
    pub fn grant(&self, a: AccountId, k: u8) -> Option<&Grant> {
        self.deleg(a, k)?.grant.as_ref()
    }

    /// `DELEGATE` (§3.3c): valida y escribe el slot. Re-delegar un slot ocupado lo reemplaza, contadores
    /// incluidos; el nonce del slot se conserva. Que `key` sea una llave válida lo verifica `dl-tx`.
    pub fn delegate(&mut self, a: AccountId, slot: u8, g: Grant, height: u64) -> Result<(), Error> {
        self.check_id(a)?;
        if !(1..=D_MAX).contains(&slot) {
            return Err(Error::BadDelegate("slot fuera de [1, D_MAX]"));
        }
        if g.kinds == 0 || g.kinds & !kinds::ALL != 0 {
            return Err(Error::BadDelegate("kinds vacío o con bits desconocidos"));
        }
        if !(0..=X_SCALE).contains(&g.cap_x) {
            return Err(Error::BadDelegate("cap_x fuera de [0, 1]"));
        }
        if let Some(to) = &g.to {
            if to.len() > TO_MAX {
                return Err(Error::BadDelegate("to con más de TO_MAX cuentas"));
            }
            if !to.windows(2).all(|w| w[0] < w[1]) {
                return Err(Error::BadDelegate("to no está en orden estricto creciente"));
            }
        }
        if g.max_deals != 0 || g.deal_cap != 0 {
            return Err(Error::BadDelegate("max_deals y deal_cap deben valer 0 en v1"));
        }
        if g.expires < height || g.expires > height.saturating_add(E_MAX.saturating_mul(self.epoch_len)) {
            return Err(Error::BadDelegate("expires fuera de [altura, altura + E_MAX épocas]"));
        }
        let m = self.meta(a);
        if g.key == m.key {
            return Err(Error::BadDelegate("la llave delegada es la maestra"));
        }
        if m.delegs.iter().any(|(&k, d)| k != slot && d.grant.as_ref().is_some_and(|x| x.key == g.key)) {
            return Err(Error::BadDelegate("la llave ya es delegada en otro slot"));
        }
        if g.used_x != 0 || g.used_deals != 0 {
            return Err(Error::BadDelegate("contadores no nulos"));
        }
        self.deleg_mut(a, slot).grant = Some(g);
        Ok(())
    }

    /// `REVOKE_DELEGATE`: efecto inmediato; el slot conserva solo su nonce.
    pub fn revoke_delegate(&mut self, a: AccountId, slot: u8) -> Result<(), Error> {
        self.check_id(a)?;
        if self.grant(a, slot).is_none() {
            return Err(Error::BadDelegate("slot sin delegación"));
        }
        self.deleg_mut(a, slot).grant = None;
        Ok(())
    }

    /// Revoca todas las delegaciones de `a` (`ROTATE_KEY`, §3.3c). Devuelve cuántas había.
    pub fn revoke_all_delegates(&mut self, a: AccountId) -> usize {
        let live: Vec<u8> =
            self.meta(a).delegs.iter().filter(|(_, d)| d.grant.is_some()).map(|(&k, _)| k).collect();
        for &k in &live {
            self.deleg_mut(a, k).grant = None;
        }
        live.len()
    }

    /// `x_min` que aplicaría hoy un `EXCHANGE` entre `a` y `b` (§4.2): el de una relación nueva, o 0.
    pub fn exchange_x_min(&self, a: AccountId, b: AccountId) -> i64 {
        let new_relation = !self.relations.contains_key(&(a.min(b), a.max(b)));
        if new_relation || !self.params.min_per_relation { self.params.x_min } else { 0 }
    }
}

//! Crecimiento e inversión con respuesta de comportamiento (LITERATURA_CRECIMIENTO.md §10, ANALISIS_SISTEMICO.md H1–H3).
//! La misma economía de `economia.rs` (hogares, comercios por rubro, gobierno, sector externo), pero ahora el ingreso
//! se gasta y se ahorra, las firmas invierten según el retorno que les queda y los dueños y trabajadores responden a
//! la tasa implícita. Cada régimen redistributivo corre como su propia economía, con la misma semilla:
//! - `none`: sin redistribución.
//! - `dl:x_min:x_ag:wage_dist`: DL; la utilidad declarada y la fracción `wage_dist` del sueldo entran a la cascada.
//! - `dl:x_min:x_ag:wage_dist:fl:ace`: además, el dueño retiene `fl` de lo declarado y, con `ace` = 1, el retorno
//!   normal ρ·K queda fuera de la cascada.
//! - `div:τ[:ace]`: impuesto τ a la utilidad distribuida, devuelto por adulto (dividendo ciudadano); con `ace` = 1,
//!   exento hasta ρ·K.
//! - `prog:τ`: impuesto τ al ingreso de cada adulto sobre la mediana, devuelto por adulto.
//!
//! Mecanismos (todos iguales en todos los regímenes):
//! - M1 margen declarado: lo distribuible se declara en la proporción `(r_decl / r_sueldo)^eps_shift`; el resto pasa al
//!   dueño como sueldo, hasta `owner_cap` × sueldo medio del rubro (0 = sin tope); el exceso se declara. Esfuerzo: la utilidad real escala con `r_dueño^eps_real`.
//! - M2 inversión: el capital sustituye importaciones (`imp = imp0·(K0/K)^phi`). Capital deseado donde el retorno
//!   marginal por `r_dueño^eta` iguala `rho + delta`. `eta` = 0 es la "nueva visión" (lo retenido no paga), 1 la tradicional.
//!   Se financia con caja, utilidad retenida y crédito (ilimitado con cierre `demand`, acotado por depósitos con `supply`).
//! - M4 trabajo: horas `ℓ = r_sueldo^e_lab · (1 + ingreso_no_ganado/sueldo)^(−e_inc)`; la utilidad de cada firma escala con
//!   el ℓ medio de su personal.
//! - M5 consumo: tasa de ahorro por quintil de ingreso, más consumo de la riqueza; la riqueza son depósitos que prestan a
//!   las firmas y cobran el interés que ellas pagan.
//!
//! - Saliencia (ESTUDIO_CRECIMIENTO §8, LITERATURA_SALIENCIA): dueños y trabajadores responden a la tasa percibida
//!   `θ·(1−r)` en vez de `1−r`; `salience` es θ en DL y `sal_tax` en los impuestos. Con `sal_half` > 0 los agentes
//!   aprenden y θ converge a 1 con esa vida media (años). `earned`: fracción de la cascada recibida que se percibe como
//!   ingreso ganado y no reduce las horas. `sal_shift` y `sal_wage` (> 0) separan el θ de la decisión de eludir y el de
//!   la tasa sobre el sueldo (canal wd) del θ de la retención del dueño.
//! - Microemprendimientos de hogares (`micro` = fracción de hogares con proyecto): producen `A·k^α` con capital propio,
//!   sin crédito, hasta `micro_k` × ingreso medio del hogar; retorno marginal alto con poco capital (de Mel et al. 2008).
//!   `mpi`: fracción del ingreso redistributivo recibido (cascada neta o devolución) que el hogar con proyecto pone
//!   directo en el negocio, además de lo que ahorra (Haushofer–Shapiro 2016, de Mel et al. 2008).
//!
//! - Gradualidad (PAPER.md, invisibilidad gradual): con `ramp` > 0 cada adulto y comercio entra a DL en un momento
//!   uniforme de [0, ramp] años (gobierno, proveedores y arranque en 0) y un trato solo deja propiedad si ambas
//!   partes ya entraron; la relación dueño-comercio va desde el inicio. En los impuestos `ramp` sube τ lineal en ese
//!   plazo (0 = escalón). Con `adapt` > 0 la percepción depende de la referencia: se ve θ·w + (1−θ)·max(0, w − w_ref),
//!   con w la cuña media de los dueños y w_ref su media móvil exponencial de `adapt` años (un cambio brusco se ve
//!   entero y se habitúa; uno gradual queda en θ). Con `jnd` > 0 solo se ve el exceso sobre ese umbral:
//!   max(0, w − w_ref − jnd) (diferencia apenas perceptible; sin umbral, toda trayectoria al mismo nivel suma el
//!   mismo exceso percibido, porque la integral del rezago de una media móvil lineal es nivel × adapt).
//! - Escenario agéntico (PAPER.md, eje): con `auto` > 0 los agentes reemplazan esa fracción de los empleados privados
//!   al cabo de `years`, en forma lineal (cada empleado tiene un umbral uniforme). El desplazado pierde el sueldo y su
//!   relación DL con el empleador; el sueldo ahorrado pasa a utilidad del comercio, salvo la fracción `agent_cut`, que
//!   se paga a un proveedor de agentes del exterior (fuga, fuera de DL y del PIB).
//! - Versión 2.0 (revisión de conclusiones 2026-11-29; todo apagado por defecto, las corridas viejas no cambian):
//!   * Agentes como cuentas. `agent_cut` es el precio del servicio de agentes como fracción del sueldo ahorrado.
//!     `agent_dom` es la fracción de ese gasto que cobra un proveedor local, con dueño local y valor agregado
//!     `agent_margin`. `agent_pref` es la fracción del gasto en proveedores externos que va a proveedores que son
//!     cuenta del ledger (la gente prefiere el agente que reparte). Bajo DL, cada comercio que usa agentes intercambia
//!     cada mes con su proveedor: el proveedor queda en parte en manos de sus clientes, y su utilidad (margen ×
//!     ingreso, con el mismo piso `fl`) entra a la cascada. Es un supuesto de mundo en DL: la porción local de un
//!     proveedor global se aproxima por los intercambios locales. El proveedor externo también recibe cascada de los
//!     comercios que posee, y eso es fuga. Sin DL, el proveedor local es de un dueño rico (div y prog lo gravan) y el
//!     externo se lleva todo.
//!   * Costo del impuesto: `tax_leak` es la fracción de lo recaudado (div, prog) que no vuelve a los hogares
//!     (administración, fuga, gasto ineficiente).
//!   * Reversibilidad política: cada período de 4 años, con probabilidad `repeal`, el impuesto queda derogado ese
//!     período (el primero rige siempre).
//!   * Círculos: con `ramp` > 0 y `circ` > 0, la entrada a DL es por rubro. Cada rubro tiene su momento U[0, ramp] y
//!     sus empleados entran con él.
//!   * Preferencia de compra: con `ramp` > 0 y `buy_pref` > 0, el consumidor pondera ×(1 + buy_pref) a los comercios
//!     que ya están en DL.
//! - Versión 3 (2026-12-07; todo apagado por defecto):
//!   * Círculo parcial persistente: con `circ_frac` > 0 (DL o div), un subconjunto aleatorio de rubros privados
//!     (fracción `circ_frac`) está en el círculo y el resto nunca entra. En DL solo intercambian cuentas del círculo:
//!     sus comercios y los adultos empleados o dueños de ellos; con `circ_cons` > 0 también todos los consumidores.
//!     Con div, el impuesto grava solo a los comercios del círculo (impuesto sectorial; la devolución es a todos).
//!     `circ_exit` > 0: cada año un comercio sale si `circ_exit`·θ_s·(1 − r_dueño) supera su umbral U[0,1], y (canal
//!     wd) un empleado se cambia a un comercio de afuera con la misma regla sobre su sueldo. `buy_pref` con círculo:
//!     solo prefiere quien tiene cuenta, y la preferencia mueve gasto también entre rubros.
//!   * Capital humano: los hogares del 40 % de abajo ponen `hk` de lo redistributivo recibido en escolaridad y salud
//!     de los hijos. Cada `hk_cost`·(ingreso pc medio) compra un año-escolar por hijo (tope `hk_smax`), que madura
//!     entre `hk_lag` y `hk_lag + hk_phase` años después y suma `hk_beta` (9 %, Psacharopoulos–Patrinos 2018) al
//!     ingreso laboral del hogar: el propio (`hk_base` 0) o el medio por adulto (`hk_base` 1). Es producción nueva.
//! - Versión 4 (2026-12-07; DESIGN §8b.7 / §10-Q29; todo apagado por defecto):
//!   * Reciprocidad (`recip` = 1, solo DL): lo que una cuenta recibe como dueña se pondera por su historia de aporte.
//!     Tasa de aporte del mes: comercio = utilidad declarada / ventas; persona = sueldo depositado en su dirección de
//!     distribución (`wage_dist` propio, también sobre el sueldo reclasificado del dueño) / sueldo. Lo recibido por
//!     cascada no cuenta. `ā` = EMA(aportado)/EMA(ingreso) con vida media `recip_half` meses (1 mes = 1 época).
//!     `f = max(f_min, min(1, ā/a*))`. `a*` (`recip_ref`): 0 = mediana de ā entre las cuentas de la red que aportan
//!     (ā > 0); 1 = para comercios, la mediana de los comercios de su rubro que aportan; para personas, la de la red.
//!     Cuentas sin ingreso propio (adultos sin sueldo): exentas, f = 1 (`recip_noinc` 0), o con ā = 0 (`recip_noinc` 1).
//!     Gobierno, proveedores externos, génesis, diáspora y proveedores de agentes: exentos (su aporte no se observa).
//!     Reparto: la autopropiedad W[j][j] no cambia; el resto de la columna se reparte entre los demás dueños en
//!     proporción a W[i][j]·f_i (no se destruye). Si ningún otro dueño tiene f > 0, lo retiene la propia cuenta j.
//!   * Respuesta (`recip_resp` = β): una vez al año cada cuenta sujeta con f < 1 compara el beneficio de llegar a
//!     `recip_over`·a* (lo que recupera de su recibo potencial como dueña, por la fracción que conserva) con el costo
//!     (lo que aporta de más, menos lo que retiene por autopropiedad; en comercios, lo que deja de sacar como sueldo).
//!     Con m = beneficio/costo, se adhiere (irreversible) si su umbral U[0,1] < min(`recip_pmax`, β·(m − 1)).
//!     β = 0,2 ancla: +5 pp de adhesión por +25 pp de match (Engelhardt–Kumar 2007) y +11 pp por un match de 50 %
//!     (Duflo et al. 2006); `recip_pmax` 0,65: ~1/3 deja plata gratis sobre la mesa (Choi–Laibson–Madrian 2011).
//!     Adherir: la persona sube su `wage_dist` a over·a*; el comercio declara al menos over·a*·ventas (tope: lo
//!     distribuible). Ambos pasan por los canales existentes (oferta laboral, esfuerzo del dueño).
//! - Versión 5 (2026-12-08; DESIGN §10-Q29, ESTUDIO_CRECIMIENTO §9f; todo apagado por defecto):
//!   * `recip_v5` = "alcance:unidad:a*fijo:k:mensual" (vacío = v4). Alcance 0 = todas las cuentas (v4); 1 = solo
//!     comercios (las personas quedan con f = 1); 2 = solo comercios, y el dueño hereda el f más bajo de sus comercios
//!     sobre todo lo que recibe como dueña. Unidad 0 = declarado/ventas (v4); 1 = declarado/distribuible (la
//!     utilidad del mes antes de elegir cuánto declarar: el proxy de utilidad verdadera del modelo). a*fijo > 0 fija
//!     la meta de los comercios (en vez de la mediana). k: f = max(f_min, min(1, ā/a*)^k). Mensual 1: el beneficio
//!     marginal de subir f entra a la decisión mensual de declarar, como un premio por peso declarado que se suma a
//!     la retención percibida r_d: (s_b·pot_b [+ h_o·pot_o con alcance 2])·∂f/∂a / ingreso (estado estacionario de la
//!     media móvil; el premio se percibe entero).
//!   * Salida de DL (`growth.dl_exit`, solo DL, sin círculo): una vez por año el comercio con dueño sale de DL para
//!     siempre si `dl_exit`·[θ_s·(1 − r_dueño) − s_b·f·pot/distribuible] supera su umbral U[0,1] (la regla de v3,
//!     neta de lo que la cuenta del comercio recibe como dueña). Afuera no intercambia ni reparte.
//!   * Registro de lo reasignado por f < 1 por grupo de destino (primer receptor): personas con ingreso propio por
//!     quintil del hogar, adultos sin ingreso propio, comercios, gobierno (y empresas públicas), exterior.
//! - Versión 6 (2026-12-08; DESIGN §10-Q27 y Q30, ESTUDIO_CRECIMIENTO §9g; todo apagado por defecto):
//!   * Retorno normal con tasa propia: en `dl:…:fl:ace`, `ace` 1 = ρ (`growth.rho`, como antes) y un valor en (0, 1)
//!     es la tasa r de la deducción r·K antes de repartir. Con r < ρ la inversión queda exenta solo en la fracción
//!     r/ρ de su retorno marginal.
//!   * Retención media del dueño (`r_avg`, ponderada por ventas): lo que no entra a la cascada ni al impuesto sobre lo
//!     distribuible (retorno normal, reserva `fl`, lo no declarado), más la autopropiedad del comercio sobre lo que
//!     entra. `r_owner` sigue siendo la marginal. Con `growth.exit_avg` 1 la salida de DL usa la cuña media.
//!   * Declaración anclada a la base tributaria (`anchor` 1, DESIGN §8c.6b): la utilidad de los comercios con dueño se
//!     declara en una fracción fija 1 − `tax_gap`, igual para DL (lo que entra a la dirección de distribución), `div`
//!     (base del impuesto) y `prog` (la utilidad del dueño en su base imponible; los sueldos se declaran enteros en
//!     los tres). Desaparece la elección de eludir (`eps_shift`): la brecha es exógena e igual para todos. Lo no
//!     declarado queda entero en el dueño (no es sueldo: no pasa por `wage_dist`).
//! El primer año (`warmup`) todos corren sin redistribución para fijar `K0`; el régimen arranca después.
//! Uso: `crecimiento scenarios/crecimiento/x.toml` → `runs/<name>/<variante>.json`.

use std::{fs, path::PathBuf, time::Instant};

use dl_core::{AccountId, Params, State, U, X_SCALE};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scenario {
    name: String,
    seed: u64,
    years: usize,
    pop: Pop,
    ext: External,
    gov: Gov,
    hh: Households,
    kinds: Vec<Kind>,
    dl: Dl,
    #[serde(default)]
    growth: Growth,
    sweep: Sweep,
}

#[derive(Deserialize)]
struct Pop {
    households: usize,
    household_size_mean: f64,
    #[serde(default = "one")]
    scale: f64,
    adults_share: f64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct External {
    fishing: f64,
    dottv: f64,
    trust_fund: f64,
    grants: f64,
    remittances: f64,
    remittance_household_share: f64,
}

#[derive(Deserialize)]
struct Gov {
    employees: usize,
    wage_mean: f64,
    #[serde(default = "sigma_wage")]
    wage_sigma: f64,
    transfers: f64,
    purchases: f64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct Households {
    consume_rate: f64,
    purchases_per_adult_day: f64,
    subsistence_per_capita: f64,
    #[serde(default)]
    imputed_rent_per_capita: f64,
    owner_pool: f64,
    #[serde(default)]
    wage_dist: f64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct Kind {
    kind: String,
    count: usize,
    #[serde(default)]
    public: bool,
    employees: usize,
    wage_mean: f64,
    spend_share: f64,
    #[serde(default)]
    gov_share: f64,
    margin: f64,
    import_share: f64,
    #[serde(default = "one")]
    popularity_sigma: f64,
    #[serde(default = "sigma_wage")]
    wage_sigma: f64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct Dl {
    dust_min: i64,
    ext_margin: f64,
    #[serde(default = "max_hops")]
    max_hops: usize,
}

#[derive(Deserialize, Clone)]
#[serde(default)]
struct Growth {
    /// Tasa de retorno exigida (real, anual) y depreciación.
    rho: f64,
    delta: f64,
    /// Elasticidad de la sustitución de importaciones al capital.
    phi: f64,
    /// Piso de la fracción importada, relativo a la inicial.
    imp_floor: f64,
    /// Años para cerrar la brecha entre capital deseado y actual.
    adj_years: f64,
    /// Máximo de la utilidad del mes que la firma retiene para invertir.
    retain_max: f64,
    /// Tasa del crédito; los depósitos cobran lo que pagan las firmas.
    r_loan: f64,
    /// Rubro que vende bienes de capital y fracción local de la inversión (el resto se importa).
    inv_kind: String,
    inv_local: f64,
    /// Tasas de ahorro por quintil de ingreso per cápita (Dynan-Skinner-Zeldes 2004).
    save: Vec<f64>,
    /// Consumo anual sobre la riqueza.
    wealth_mpc: f64,
    /// Riqueza inicial en años de ingreso, escalada por la tasa de ahorro del quintil.
    wealth0: f64,
    /// Fracción del consumo que se compra en comercios locales.
    local_share: f64,
    /// Oferta laboral: elasticidad al sueldo neto y efecto ingreso del ingreso no ganado.
    e_lab: f64,
    e_inc: f64,
    /// Elasticidad de la utilidad real (esfuerzo del dueño) a lo que el dueño retiene.
    eps_real: f64,
    /// Microemprendimientos: curvatura, capital óptimo en años de ingreso medio del hogar, depreciación y fracción
    /// máxima de la riqueza del hogar que se pone en el negocio.
    micro_alpha: f64,
    micro_k: f64,
    micro_delta: f64,
    micro_wealth: f64,
    warmup_months: usize,
    cascade_tol: f64,
    /// v3 capital humano: fracción más pobre de hogares que destina `hk` (quintiles bajos), costo de un año-escolar
    /// adicional por hijo en años de ingreso per cápita medio, retorno minceriano por año, rezago hasta que la primera
    /// cohorte entra al trabajo, años en que la cohorte tratada reemplaza a la fuerza laboral del hogar y tope de años
    /// adicionales por hijo.
    hk_q: f64,
    hk_cost: f64,
    hk_beta: f64,
    hk_lag: f64,
    hk_phase: f64,
    hk_smax: f64,
    /// v4 reciprocidad: tope de adhesión y sobre-cumplimiento de la meta a*.
    recip_pmax: f64,
    recip_over: f64,
    /// v4: 1 = los proveedores externos (venden a la red y no reparten) cuentan con ā = 0; 0 = exentos (f = 1).
    recip_ext: f64,
    /// v5: escala de la salida de DL de los comercios (0 = sin salida).
    dl_exit: f64,
    /// v6: 1 = la salida de DL usa la cuña media (con retorno normal) en vez de la marginal.
    exit_avg: f64,
}

impl Default for Growth {
    fn default() -> Self {
        Growth {
            rho: 0.08,
            delta: 0.06,
            phi: 0.3,
            imp_floor: 0.3,
            adj_years: 2.0,
            retain_max: 0.5,
            r_loan: 0.06,
            inv_kind: "construccion".into(),
            inv_local: 0.4,
            save: vec![0.014, 0.09, 0.111, 0.173, 0.236],
            wealth_mpc: 0.04,
            wealth0: 1.0,
            local_share: 0.9,
            e_lab: 0.2,
            e_inc: 0.1,
            eps_real: 0.1,
            micro_alpha: 0.3,
            micro_k: 0.2,
            micro_delta: 0.1,
            micro_wealth: 0.5,
            warmup_months: 12,
            cascade_tol: 1e-7,
            hk_q: 0.4,
            hk_cost: 0.5,
            hk_beta: 0.09,
            hk_lag: 8.0,
            hk_phase: 20.0,
            hk_smax: 4.0,
            recip_pmax: 0.65,
            recip_over: 1.05,
            recip_ext: 1.0,
            dl_exit: 0.0,
            exit_avg: 0.0,
        }
    }
}

#[derive(Deserialize)]
struct Sweep {
    regimes: Vec<String>,
    #[serde(default = "zero_v")]
    eps_shift: Vec<f64>,
    #[serde(default = "zero_v")]
    eta: Vec<f64>,
    /// Vacío = solo `growth.eps_real`.
    #[serde(default)]
    eps_real: Vec<f64>,
    #[serde(default = "demand_v")]
    closure: Vec<String>,
    #[serde(default)]
    seeds: Vec<u64>,
    /// Tope al sueldo del dueño en múltiplos del sueldo medio del rubro; 0 = sin tope.
    #[serde(default = "zero_v")]
    owner_cap: Vec<f64>,
    /// Saliencia de la tasa implícita de DL y de los impuestos (1 = se percibe entera).
    #[serde(default = "one_v")]
    salience: Vec<f64>,
    #[serde(default = "one_v")]
    sal_tax: Vec<f64>,
    /// Vida media del aprendizaje de la tasa, en años; 0 = no aprenden.
    #[serde(default = "zero_v")]
    sal_half: Vec<f64>,
    /// Fracción de la cascada recibida que se percibe como ingreso ganado.
    #[serde(default = "zero_v")]
    earned: Vec<f64>,
    /// θ propio de la decisión de eludir (declarar o sacar como sueldo); 0 = el mismo θ del régimen.
    /// La literatura dice que eludir es prestar atención: θ_shift = 1 (ESTUDIO_CRECIMIENTO §9).
    #[serde(default = "zero_v")]
    sal_shift: Vec<f64>,
    /// θ propio de la tasa sobre el sueldo (canal wd en DL, tramo alto en prog); 0 = el mismo θ del régimen.
    #[serde(default = "zero_v")]
    sal_wage: Vec<f64>,
    /// Fracción de hogares con microemprendimiento; 0 = sin el canal.
    #[serde(default = "zero_v")]
    micro: Vec<f64>,
    #[serde(default = "zero_v")]
    mpi: Vec<f64>,
    /// Años de entrada gradual (DL: adopción por cuenta; impuestos: τ lineal); 0 = escalón.
    #[serde(default = "zero_v")]
    ramp: Vec<f64>,
    /// Años de habituación de la percepción por referencia; 0 = sin referencia.
    #[serde(default = "zero_v")]
    adapt: Vec<f64>,
    /// Umbral de la cuña que no se percibe sobre la referencia (con `adapt`).
    #[serde(default = "zero_v")]
    jnd: Vec<f64>,
    /// Fracción de empleados privados reemplazada por agentes al final; 0 = sin automatización.
    #[serde(default = "zero_v")]
    auto: Vec<f64>,
    /// Fracción del sueldo ahorrado que cobra un proveedor de agentes externo.
    #[serde(default = "zero_v")]
    agent_cut: Vec<f64>,
    /// v2: fracción del gasto en agentes que cobra un proveedor local (con dueño local).
    #[serde(default = "zero_v")]
    agent_dom: Vec<f64>,
    /// v2: fracción del gasto en proveedores externos que va a proveedores que son cuenta de DL (solo bajo DL).
    #[serde(default = "zero_v")]
    agent_pref: Vec<f64>,
    /// v2: margen (valor agregado) del proveedor de agentes sobre su ingreso.
    #[serde(default = "half")]
    agent_margin: f64,
    /// v2: fracción de lo recaudado por div y prog que no vuelve a los hogares.
    #[serde(default = "zero_v")]
    tax_leak: Vec<f64>,
    /// v2: probabilidad de derogación del impuesto en cada período de 4 años.
    #[serde(default = "zero_v")]
    repeal: Vec<f64>,
    /// v2: entrada a DL por rubro (círculos productivos), con `ramp` > 0.
    #[serde(default = "zero_v")]
    circ: Vec<f64>,
    /// v2: preferencia de compra por comercios en DL, con `ramp` > 0.
    #[serde(default = "zero_v")]
    buy_pref: Vec<f64>,
    /// v3: círculos con adopción parcial persistente. Fracción de rubros privados (elegidos al azar por semilla) que
    /// adoptan DL completos; los demás nunca. 0 = toda la economía. En `div` el impuesto grava solo esos rubros.
    #[serde(default = "zero_v")]
    circ_frac: Vec<f64>,
    /// v3: 1 = todos los adultos tienen cuenta como consumidores (comprar a un comercio del círculo deja propiedad);
    /// 0 = solo los miembros del círculo (empleados y dueños de sus comercios).
    #[serde(default = "zero_v")]
    circ_cons: Vec<f64>,
    /// v3: elusión por salida del círculo. Cada comercio (y cada empleado, por el canal wd) tiene un umbral U(0,1) y
    /// sale del círculo, para siempre, cuando `circ_exit` × cuña percibida lo supera.
    #[serde(default = "zero_v")]
    circ_exit: Vec<f64>,
    /// v3: capital humano. Fracción del ingreso redistributivo que reciben los hogares de los quintiles bajos y que va
    /// a escolaridad/salud de los hijos.
    #[serde(default = "zero_v")]
    hk: Vec<f64>,
    /// v3: base de ingreso sobre la que rinde la escolaridad: 0 = lo que ganan hoy los adultos del hogar (margen
    /// intensivo); 1 = lo que gana en promedio un adulto de la economía (incluye el margen extensivo: conseguir empleo).
    #[serde(default = "zero_v")]
    hk_base: Vec<f64>,
    /// v4: reciprocidad (DESIGN §8b.7); 1 = activa (solo DL).
    #[serde(default = "zero_v")]
    recip: Vec<f64>,
    /// v4: a* de la red (0) o del rubro para comercios (1).
    #[serde(default = "zero_v")]
    recip_ref: Vec<f64>,
    /// v4: piso f_min del factor de reciprocidad.
    #[serde(default = "zero_v")]
    recip_fmin: Vec<f64>,
    /// v4: β de la respuesta de adhesión (0 = sin respuesta).
    #[serde(default = "zero_v")]
    recip_resp: Vec<f64>,
    /// v4: vida media de la media móvil del aporte, en meses (épocas).
    #[serde(default = "six_v")]
    recip_half: Vec<f64>,
    /// v4: 0 = cuentas sin ingreso propio exentas (f = 1); 1 = cuentan con ā = 0.
    #[serde(default = "zero_v")]
    recip_noinc: Vec<f64>,
    /// v5: variantes "alcance:unidad:a*fijo:k:mensual" (vacío = v4).
    #[serde(default = "empty_s")]
    recip_v5: Vec<String>,
    /// v6: 1 = declaración anclada a la base tributaria (DL, div y prog con la misma brecha `tax_gap`).
    #[serde(default = "zero_v")]
    anchor: Vec<f64>,
    /// v6: brecha tributaria: fracción de la utilidad que no se declara (con `anchor` 1).
    #[serde(default = "zero_v")]
    tax_gap: Vec<f64>,
}

fn empty_s() -> Vec<String> {
    vec![String::new()]
}

fn half() -> f64 {
    0.5
}

fn one() -> f64 {
    1.0
}
fn sigma_wage() -> f64 {
    0.4
}
fn max_hops() -> usize {
    200
}
fn zero_v() -> Vec<f64> {
    vec![0.0]
}
fn six_v() -> Vec<f64> {
    vec![6.0]
}
fn one_v() -> Vec<f64> {
    vec![1.0]
}
fn demand_v() -> Vec<String> {
    vec!["demand".into()]
}

fn to_x(f: f64) -> i64 {
    ((f * X_SCALE as f64).round() as i64).clamp(0, X_SCALE)
}

#[derive(Clone, Copy, Debug)]
enum Regime {
    None,
    /// `fl`: fracción de la utilidad declarada que el dueño retiene antes de la cascada.
    /// `ace`: el retorno normal del capital (r·K) queda fuera de la cascada; 0 = no, ≥ 1 = r = ρ, (0, 1) = esa r.
    Dl { x_min: f64, x_ag: f64, wd: f64, fl: f64, ace: f64 },
    Div { tau: f64, ace: bool },
    Prog { tau: f64 },
}

fn parse_regime(r: &str) -> Regime {
    let p: Vec<&str> = r.split(':').collect();
    let f = |i: usize| p[i].parse::<f64>().expect("número en el régimen");
    match p[0] {
        "none" => Regime::None,
        "dl" => {
            let opt = |i: usize| if p.len() > i { f(i) } else { 0.0 };
            Regime::Dl { x_min: f(1), x_ag: f(2), wd: opt(3), fl: opt(4), ace: opt(5) }
        }
        "div" => Regime::Div { tau: f(1), ace: p.len() > 2 && f(2) > 0.0 },
        "prog" => Regime::Prog { tau: f(1) },
        _ => panic!("régimen desconocido: {r}"),
    }
}

#[derive(Clone)]
struct Job {
    regime: String,
    eps: f64,
    eta: f64,
    /// Elasticidad del esfuerzo del dueño (pisa `growth.eps_real`).
    er: f64,
    closure: String,
    seed: u64,
    cap: f64,
    sal: f64,
    sal_tax: f64,
    half: f64,
    earned: f64,
    sal_shift: f64,
    sal_wage: f64,
    micro: f64,
    mpi: f64,
    ramp: f64,
    adapt: f64,
    jnd: f64,
    auto: f64,
    agent_cut: f64,
    agent_dom: f64,
    agent_pref: f64,
    tax_leak: f64,
    repeal: f64,
    circ: f64,
    buy_pref: f64,
    circ_frac: f64,
    circ_cons: f64,
    circ_exit: f64,
    hk: f64,
    hk_base: f64,
    recip: f64,
    recip_ref: f64,
    recip_fmin: f64,
    recip_resp: f64,
    recip_half: f64,
    recip_noinc: f64,
    /// v5: alcance, unidad, a* fijo (0 = mediana), exponente k y canal mensual.
    rc_v5: String,
    rc_scope: f64,
    rc_unit: f64,
    rc_fix: f64,
    rc_k: f64,
    rc_mon: f64,
    /// v6: declaración anclada a la base tributaria y brecha.
    anchor: f64,
    gap: f64,
}

impl Job {
    /// Sufijo del archivo con los parámetros de saliencia y microemprendimiento que no están en su valor neutro.
    fn suffix(&self) -> String {
        let mut x = String::new();
        if self.cap > 0.0 {
            x += &format!("_cap{}", self.cap);
        }
        if self.sal != 1.0 {
            x += &format!("_sal{}", self.sal);
        }
        if self.sal_tax != 1.0 {
            x += &format!("_salt{}", self.sal_tax);
        }
        if self.half > 0.0 {
            x += &format!("_half{}", self.half);
        }
        if self.earned > 0.0 {
            x += &format!("_earn{}", self.earned);
        }
        if self.sal_shift > 0.0 {
            x += &format!("_sals{}", self.sal_shift);
        }
        if self.sal_wage > 0.0 {
            x += &format!("_salw{}", self.sal_wage);
        }
        if self.micro > 0.0 {
            x += &format!("_micro{}", self.micro);
        }
        if self.mpi > 0.0 {
            x += &format!("_mpi{}", self.mpi);
        }
        if self.ramp > 0.0 {
            x += &format!("_ramp{}", self.ramp);
        }
        if self.adapt > 0.0 {
            x += &format!("_adapt{}", self.adapt);
        }
        if self.jnd > 0.0 {
            x += &format!("_jnd{}", self.jnd);
        }
        if self.auto > 0.0 {
            x += &format!("_auto{}", self.auto);
        }
        if self.agent_cut > 0.0 {
            x += &format!("_cut{}", self.agent_cut);
        }
        for (k, v) in [("dom", self.agent_dom), ("pref", self.agent_pref), ("leak", self.tax_leak), ("rep", self.repeal), ("circ", self.circ), ("buy", self.buy_pref), ("cf", self.circ_frac), ("cc", self.circ_cons), ("cx", self.circ_exit), ("hk", self.hk), ("hkb", self.hk_base)] {
            if v > 0.0 {
                x += &format!("_{k}{v}");
            }
        }
        if self.recip > 0.0 {
            x += &format!("_rc{}_ref{}_fm{}_rs{}_rh{}_ni{}", self.recip, self.recip_ref, self.recip_fmin, self.recip_resp, self.recip_half, self.recip_noinc);
            if !self.rc_v5.is_empty() {
                x += &format!("_v5-{}", self.rc_v5.replace(':', "-"));
            }
        }
        if self.anchor > 0.0 {
            x += &format!("_anc_gap{}", self.gap);
        }
        x
    }
}

/// Retención percibida: el agente ve la fracción θ de la tasa `1 − r`.
/// Impuesto a la fracción `f` de su τ (entrada lineal); DL no cambia.
fn scaled(r: Regime, f: f64) -> Regime {
    match r {
        Regime::Div { tau, ace } => Regime::Div { tau: tau * f, ace },
        Regime::Prog { tau } => Regime::Prog { tau: tau * f },
        x => x,
    }
}

fn perceived(r: f64, th: f64) -> f64 {
    1.0 - th * (1.0 - r)
}

fn main() {
    let path = std::env::args().nth(1).expect("uso: crecimiento <escenario.toml>");
    let mut sc: Scenario = toml::from_str(&fs::read_to_string(&path).expect("leer escenario")).expect("TOML válido");
    let k = sc.pop.scale;
    if k != 1.0 {
        let n = |x: usize| ((x as f64 * k).round() as usize).max(1);
        sc.pop.households = n(sc.pop.households);
        sc.gov.employees = n(sc.gov.employees);
        for m in [&mut sc.ext.remittances, &mut sc.gov.transfers, &mut sc.gov.purchases] {
            *m *= k;
        }
        for kd in &mut sc.kinds {
            kd.count = n(kd.count);
            kd.employees = n(kd.employees);
        }
    }
    let out_dir = PathBuf::from("runs").join(&sc.name);
    fs::create_dir_all(&out_dir).unwrap();
    let seeds = if sc.sweep.seeds.is_empty() { vec![sc.seed] } else { sc.sweep.seeds.clone() };
    let mut jobs: Vec<Job> = Vec::new();
    for r in &sc.sweep.regimes {
        // Sin redistribución, eps y eta no cambian nada: una sola variante.
        let none = matches!(parse_regime(r), Regime::None);
        let eps: Vec<f64> = if none { vec![0.0] } else { sc.sweep.eps_shift.clone() };
        let eta: Vec<f64> = if none { vec![0.0] } else { sc.sweep.eta.clone() };
        let ers: Vec<f64> = if none || sc.sweep.eps_real.is_empty() { vec![sc.growth.eps_real] } else { sc.sweep.eps_real.clone() };
        for &e in &eps {
            for &h in &eta {
                for &er in &ers {
                    for c in &sc.sweep.closure {
                        for &cap in if none { &[0.0][..] } else { &sc.sweep.owner_cap[..] } {
                            for (micro, mpi) in sc.sweep.micro.iter().flat_map(|&m| sc.sweep.mpi.iter().filter(move |&&v| m > 0.0 || v == 0.0).map(move |&v| (m, v))) {
                                // La saliencia solo cambia algo en su régimen; `none` corre una vez por micro.
                                let dl = r.starts_with("dl");
                                let sals: &[f64] = if dl { &sc.sweep.salience } else { &[1.0] };
                                let salts: &[f64] = if !dl && !none { &sc.sweep.sal_tax } else { &[1.0] };
                                let halves: &[f64] = if none { &[0.0] } else { &sc.sweep.sal_half };
                                let earns: &[f64] = if dl { &sc.sweep.earned } else { &[0.0] };
                                for &sal in sals {
                                    for &sal_tax in salts {
                                        for &half in halves {
                                            if half > 0.0 && (if dl { sal } else { sal_tax }) >= 1.0 {
                                                continue; // aprender no cambia nada si ya perciben todo
                                            }
                                            let shifts: &[f64] = if none { &[0.0] } else { &sc.sweep.sal_shift };
                                            let wages: &[f64] = if none { &[0.0] } else { &sc.sweep.sal_wage };
                                            for &earned in earns {
                                                for &sal_shift in shifts {
                                                    for &sal_wage in wages {
                                                        let ramps: &[f64] = if none { &[0.0] } else { &sc.sweep.ramp };
                                                        let adapts: &[f64] = if none || (if dl { sal } else { sal_tax }) >= 1.0 { &[0.0] } else { &sc.sweep.adapt };
                                                        for &ramp in ramps {
                                                            for &adapt in adapts {
                                                                for &jnd in if adapt > 0.0 { &sc.sweep.jnd[..] } else { &[0.0][..] } {
                                                                for &auto in &sc.sweep.auto {
                                                                    let cuts: &[f64] = if auto > 0.0 { &sc.sweep.agent_cut } else { &[0.0] };
                                                                    for &agent_cut in cuts {
                                                                        for &z in &seeds {
                                                                            jobs.push(Job { regime: r.clone(), eps: e, eta: h, er, closure: c.clone(), seed: z, cap, sal, sal_tax, half, earned, sal_shift, sal_wage, micro, mpi, ramp, adapt, jnd, auto, agent_cut, agent_dom: 0.0, agent_pref: 0.0, tax_leak: 0.0, repeal: 0.0, circ: 0.0, buy_pref: 0.0, circ_frac: 0.0, circ_cons: 0.0, circ_exit: 0.0, hk: 0.0, hk_base: 0.0, recip: 0.0, recip_ref: 0.0, recip_fmin: 0.0, recip_resp: 0.0, recip_half: 6.0, recip_noinc: 0.0, rc_v5: String::new(), rc_scope: 0.0, rc_unit: 0.0, rc_fix: 0.0, rc_k: 1.0, rc_mon: 0.0, anchor: 0.0, gap: 0.0 });
                                                                        }
                                                                    }
                                                                }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // v2: cada eje nuevo solo se abre donde cambia algo.
    let mut jobs2: Vec<Job> = Vec::new();
    let zero = [0.0];
    let empty = empty_s();
    for j in &jobs {
        let dl = j.regime.starts_with("dl");
        let tax = j.regime.starts_with("div") || j.regime.starts_with("prog");
        let div = j.regime.starts_with("div");
        let none = j.regime == "none";
        let agents = j.auto > 0.0 && j.agent_cut > 0.0;
        let w = &sc.sweep;
        for &agent_dom in if agents { &w.agent_dom[..] } else { &zero[..] } {
            for &agent_pref in if agents && dl { &w.agent_pref[..] } else { &zero[..] } {
                for &tax_leak in if tax { &w.tax_leak[..] } else { &zero[..] } {
                    for &repeal in if tax { &w.repeal[..] } else { &zero[..] } {
                        for &circ in if dl && j.ramp > 0.0 { &w.circ[..] } else { &zero[..] } {
                            // v3: el círculo parcial aplica a DL y al impuesto sectorial (div); prog es siempre general.
                            for &circ_frac in if dl || div { &w.circ_frac[..] } else { &zero[..] } {
                                let cm = circ_frac > 0.0;
                                for &circ_cons in if dl && cm { &w.circ_cons[..] } else { &zero[..] } {
                                    for &circ_exit in if cm { &w.circ_exit[..] } else { &zero[..] } {
                                        for &buy_pref in if dl && (j.ramp > 0.0 || cm) { &w.buy_pref[..] } else { &zero[..] } {
                                            for &hk in if none { &zero[..] } else { &w.hk[..] } {
                                                for &hk_base in if hk > 0.0 { &w.hk_base[..] } else { &zero[..] } {
                                                    // v4: reciprocidad, solo DL y sin círculo parcial.
                                                    for &recip in if dl && circ_frac == 0.0 { &w.recip[..] } else { &zero[..] } {
                                                        let rc = recip > 0.0;
                                                        for &recip_ref in if rc { &w.recip_ref[..] } else { &zero[..] } {
                                                            for &recip_fmin in if rc { &w.recip_fmin[..] } else { &zero[..] } {
                                                                for &recip_resp in if rc { &w.recip_resp[..] } else { &zero[..] } {
                                                                    for &recip_half in if rc { &w.recip_half[..] } else { &[6.0][..] } {
                                                                        for &recip_noinc in if rc { &w.recip_noinc[..] } else { &zero[..] } {
                                                                            for v5 in if rc { &w.recip_v5[..] } else { &empty[..] } {
                                                                                let p: Vec<f64> = if v5.is_empty() { vec![0.0, 0.0, 0.0, 1.0, 0.0] } else { v5.split(':').map(|x| x.parse().expect("recip_v5: número")).collect() };
                                                                                assert_eq!(p.len(), 5, "recip_v5 = alcance:unidad:a*fijo:k:mensual");
                                                                                // v6: anclaje a la base tributaria (DL, div y prog, sin círculo).
                                                                                for &anchor in if (dl || tax) && circ_frac == 0.0 { &w.anchor[..] } else { &zero[..] } {
                                                                                    for &gap in if anchor > 0.0 { &w.tax_gap[..] } else { &zero[..] } {
                                                                                        jobs2.push(Job { agent_dom, agent_pref, tax_leak, repeal, circ, buy_pref, circ_frac, circ_cons, circ_exit, hk, hk_base, recip, recip_ref, recip_fmin, recip_resp, recip_half, recip_noinc, rc_v5: v5.clone(), rc_scope: p[0], rc_unit: p[1], rc_fix: p[2], rc_k: p[3], rc_mon: p[4], anchor, gap, ..j.clone() });
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut jobs = jobs2;
    let only: Option<String> = std::env::args().nth(2);
    if let Some(o) = &only {
        jobs.retain(|j| j.regime.contains(o.as_str()));
    }
    eprintln!("{} corridas", jobs.len());
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Las de DL son las más lentas: primero.
    jobs.sort_by_key(|j| !j.regime.starts_with("dl"));
    jobs.reverse();
    let queue = std::sync::Mutex::new(jobs);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let (sc, out_dir, queue) = (&sc, &out_dir, &queue);
            scope.spawn(move || loop {
                let Some(j) = queue.lock().unwrap().pop() else { break };
                let t = Instant::now();
                let file = out_dir.join(format!("{}_eps{}_eta{}_er{}{}_{}_s{}", j.regime.replace(':', "-"), j.eps, j.eta, j.er, j.suffix(), j.closure, j.seed));
                if fs::metadata(format!("{}.json", file.display())).is_ok() {
                    continue;
                }
                run(sc, &j, &file);
                eprintln!("{} listo en {:.0}s", file.display(), t.elapsed().as_secs_f64());
            });
        }
    });
}

// ---------- Agentes ----------

struct Adult {
    id: AccountId,
    hh: usize,
    /// Sueldo anual a jornada completa.
    wage: f64,
    employer: Option<AccountId>,
    /// Horas relativas (M4).
    ell: f64,
}

struct Biz {
    id: AccountId,
    kind: usize,
    owner: Option<usize>,
    pop: f64,
    k: f64,
    k0: f64,
    cash: f64,
    debt: f64,
    imp: f64,
    sales_ann: f64,
    /// Retención efectiva del dueño sobre la utilidad marginal y factor de esfuerzo resultante.
    r_owner: f64,
    /// Retención sobre el retorno marginal del capital (M2); difiere de `r_owner` con `ace`.
    r_inv: f64,
    /// v6: retención media (incluye el retorno normal que queda fuera de la cascada).
    r_avg: f64,
    effort: f64,
}

fn lognormal(rng: &mut ChaCha8Rng, mean: f64, sigma: f64) -> f64 {
    let (u1, u2): (f64, f64) = (rng.random_range(f64::EPSILON..1.0), rng.random());
    let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    mean * (sigma * z - sigma * sigma / 2.0).exp()
}

fn poisson(rng: &mut ChaCha8Rng, l: f64) -> usize {
    let (mut k, mut p, u) = (0, (-l).exp(), rng.random::<f64>());
    let mut s = p;
    while u > s && k < 50 {
        k += 1;
        p *= l / k as f64;
        s += p;
    }
    k
}

fn pick(cum: &[f64], u: f64) -> usize {
    let t = u * cum[cum.len() - 1];
    cum.partition_point(|&c| c < t).min(cum.len() - 1)
}

fn run(sc: &Scenario, job: &Job, file: &PathBuf) {
    let g = &sc.growth;
    let regime = parse_regime(&job.regime);
    let (eps, eta, supply) = (job.eps, job.eta, job.closure == "supply");
    let mut rng = ChaCha8Rng::seed_from_u64(job.seed);
    let (x_min, x_ag, wd) = match regime {
        Regime::Dl { x_min, x_ag, wd, .. } => (x_min, x_ag, wd),
        _ => (0.01, 0.0, 0.0),
    };
    let (fl, ace_r) = match regime {
        Regime::Dl { fl, ace, .. } => (fl, if ace >= 1.0 { g.rho } else { ace.max(0.0) }),
        _ => (0.0, 0.0),
    };
    let ace = ace_r > 0.0;
    // v6: fracción del retorno marginal de la inversión que queda exenta (r/ρ).
    let ace_a = (ace_r / g.rho).min(1.0);
    let anchored = job.anchor > 0.0 && job.circ_frac == 0.0;
    let is_dl = matches!(regime, Regime::Dl { .. });
    let mut s = State::new(Params { x_min: to_x(x_min), dust_min: sc.dl.dust_min, min_per_relation: true, reserve_max: U / 2 });
    let x_ag = to_x(x_ag);
    // DL activo: se enciende al terminar el calentamiento.
    let mut dl_on = false;
    let ex = |s: &mut State, on: bool, a: AccountId, b: AccountId, x: i64| {
        if on {
            s.exchange(a, b, x, x).expect("intercambio válido");
        }
    };

    let genesis: AccountId = 0;
    let gov = s.create_account();
    let diaspora = s.create_account();
    let suppliers: Vec<AccountId> = sc.kinds.iter().map(|_| s.create_account()).collect();

    // Hogares y adultos.
    let mut hh_size = Vec::with_capacity(sc.pop.households);
    let mut hh_adults: Vec<Vec<usize>> = Vec::new();
    let mut adults: Vec<Adult> = Vec::new();
    for h in 0..sc.pop.households {
        let size = (1 + poisson(&mut rng, sc.pop.household_size_mean - 1.0)).max(1);
        let na = ((size as f64 * sc.pop.adults_share).round() as usize).clamp(1, size);
        hh_size.push(size as f64);
        let mut members = Vec::new();
        for _ in 0..na {
            members.push(adults.len());
            adults.push(Adult { id: s.create_account(), hh: h, wage: 0.0, employer: None, ell: 1.0 });
        }
        hh_adults.push(members);
    }
    let n_hh = sc.pop.households;
    let n_ad = adults.len();

    // Comercios.
    let mut biz: Vec<Biz> = Vec::new();
    let mut by_kind: Vec<Vec<usize>> = vec![Vec::new(); sc.kinds.len()];
    for (k, kd) in sc.kinds.iter().enumerate() {
        for _ in 0..kd.count {
            by_kind[k].push(biz.len());
            let pop = lognormal(&mut rng, 1.0, kd.popularity_sigma);
            biz.push(Biz {
                id: s.create_account(),
                kind: k,
                owner: None,
                pop,
                k: 0.0,
                k0: 0.0,
                cash: 0.0,
                debt: 0.0,
                imp: kd.import_share,
                sales_ann: 0.0,
                r_owner: 1.0,
                r_inv: 1.0,
                r_avg: 1.0,
                effort: 1.0,
            });
        }
    }
    let pop_cum: Vec<Vec<f64>> = by_kind
        .iter()
        .map(|ids| {
            ids.iter()
                .scan(0.0, |a, &b| {
                    *a += biz[b].pop;
                    Some(*a)
                })
                .collect()
        })
        .collect();
    let inv_k = sc.kinds.iter().position(|kd| kd.kind == g.inv_kind).filter(|&k| !by_kind[k].is_empty());

    // Empleo.
    let mut free: Vec<usize> = (0..n_ad).collect();
    for i in (1..free.len()).rev() {
        free.swap(i, rng.random_range(0..=i));
    }
    for _ in 0..sc.gov.employees.min(free.len()) {
        let a = free.pop().unwrap();
        adults[a].wage = lognormal(&mut rng, sc.gov.wage_mean, sc.gov.wage_sigma);
        adults[a].employer = Some(gov);
    }
    let ix: std::collections::HashMap<AccountId, usize> = biz.iter().enumerate().map(|(i, b)| (b.id, i)).collect();
    for (k, kd) in sc.kinds.iter().enumerate() {
        if by_kind[k].is_empty() {
            continue;
        }
        for _ in 0..kd.employees.min(free.len()) {
            let a = free.pop().unwrap();
            let b = by_kind[k][pick(&pop_cum[k], rng.random())];
            adults[a].wage = lognormal(&mut rng, kd.wage_mean, kd.wage_sigma);
            adults[a].employer = Some(biz[b].id);
        }
    }
    let mut staff: Vec<Vec<usize>> = vec![Vec::new(); biz.len()];
    for (ai, a) in adults.iter().enumerate() {
        if let Some(&bi) = a.employer.and_then(|e| ix.get(&e)) {
            staff[bi].push(ai);
        }
    }

    // Remesas, transferencias y subsistencia por hogar (anual).
    let mut remit = vec![0.0; n_hh];
    let receivers: Vec<usize> = (0..n_hh).filter(|_| rng.random::<f64>() < sc.ext.remittance_household_share).collect();
    let weights: Vec<f64> = receivers.iter().map(|_| lognormal(&mut rng, 1.0, 0.8)).collect();
    let wsum: f64 = weights.iter().sum::<f64>().max(1e-9);
    for (&h, w) in receivers.iter().zip(&weights) {
        remit[h] = sc.ext.remittances * w / wsum;
    }
    let transfer = sc.gov.transfers / n_hh as f64;
    let subsist: Vec<f64> = hh_size.iter().map(|&z| z * (sc.hh.subsistence_per_capita + sc.hh.imputed_rent_per_capita)).collect();

    // Dueños.
    let mut rich: Vec<usize> = (0..n_ad).collect();
    rich.sort_by(|&a, &b| {
        let v = |i: usize| adults[i].wage + remit[adults[i].hh] / hh_adults[adults[i].hh].len() as f64;
        v(b).total_cmp(&v(a))
    });
    rich.truncate(((n_ad as f64 * sc.hh.owner_pool) as usize).max(1));
    for b in biz.iter_mut() {
        if !sc.kinds[b.kind].public {
            b.owner = Some(rich[rng.random_range(0..rich.len())]);
        }
    }
    // v2: proveedores de agentes (cuentas propias; el local tiene un dueño rico, con RNG aparte).
    let prov_dom = s.create_account();
    let prov_for = s.create_account();
    let prov_owner = rich[ChaCha8Rng::seed_from_u64(job.seed ^ 0x70726f76).random_range(0..rich.len())];
    // v3: círculo parcial persistente (RNG aparte). `in_circ`: el comercio está en el círculo (en DL, o gravado por el
    // impuesto sectorial); `member`: adulto empleado o dueño de un comercio del círculo al inicio. Las empresas
    // públicas y el gobierno quedan afuera.
    let circ_mode = job.circ_frac > 0.0 && (is_dl || matches!(regime, Regime::Div { .. }));
    let mut kind_in = vec![true; sc.kinds.len()];
    if circ_mode {
        let mut crng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x63697263);
        let mut pk: Vec<usize> = (0..sc.kinds.len()).filter(|&k| !sc.kinds[k].public && !by_kind[k].is_empty()).collect();
        for i in (1..pk.len()).rev() {
            pk.swap(i, crng.random_range(0..=i));
        }
        let n_in = ((job.circ_frac * pk.len() as f64).round() as usize).clamp(1, pk.len());
        kind_in = vec![false; sc.kinds.len()];
        for &k in &pk[..n_in] {
            kind_in[k] = true;
        }
    }
    let mut in_circ: Vec<bool> = biz.iter().map(|b| !circ_mode || kind_in[b.kind]).collect();
    let in_circ0 = in_circ.clone();
    let mut member = vec![!circ_mode; n_ad];
    if circ_mode {
        for (bi, b) in biz.iter().enumerate() {
            if in_circ[bi] {
                if let Some(o) = b.owner {
                    member[o] = true;
                }
                for &i in &staff[bi] {
                    member[i] = true;
                }
            }
        }
    }
    let hh_in: Vec<bool> = (0..n_hh).map(|h| hh_adults[h].iter().any(|&i| member[i])).collect();
    let mut urng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x65786974);
    let u_exit: Vec<f64> = biz.iter().map(|_| urng.random::<f64>()).collect();
    let u_wexit: Vec<f64> = adults.iter().map(|_| urng.random::<f64>()).collect();
    let (mut firms_exited, mut workers_moved) = (0usize, 0usize);
    let spend_cum: Vec<f64> = sc
        .kinds
        .iter()
        .enumerate()
        .scan(0.0, |acc, (k, kd)| {
            *acc += if by_kind[k].is_empty() { 0.0 } else { kd.spend_share };
            Some(*acc)
        })
        .collect();
    let gov_total: f64 = sc.kinds.iter().enumerate().filter(|(k, _)| !by_kind[*k].is_empty()).map(|(_, kd)| kd.gov_share).sum();

    // Riqueza inicial y presupuesto: por ingreso monetario sin utilidades (aún desconocidas).
    let save_of = |rank_frac: f64| g.save[((rank_frac * g.save.len() as f64) as usize).min(g.save.len() - 1)];
    let mut wealth = vec![0.0f64; n_hh];
    let mut budget = vec![0.0f64; n_ad]; // gasto local diario por adulto
    {
        let y: Vec<f64> = (0..n_hh).map(|h| hh_adults[h].iter().map(|&i| adults[i].wage).sum::<f64>() + remit[h] + transfer).collect();
        let mut ord: Vec<usize> = (0..n_hh).collect();
        ord.sort_by(|&a, &b| (y[a] / hh_size[a]).total_cmp(&(y[b] / hh_size[b])));
        let mean_s: f64 = g.save.iter().sum::<f64>() / g.save.len() as f64;
        for (r, &h) in ord.iter().enumerate() {
            let sv = save_of(r as f64 / n_hh as f64);
            wealth[h] = g.wealth0 * y[h] * sv / mean_s;
            let c = (1.0 - sv) * y[h] + g.wealth_mpc * wealth[h];
            for &i in &hh_adults[h] {
                budget[i] = g.local_share * c / hh_adults[h].len() as f64 / 360.0;
            }
        }
    }

    // Arranque de DL: la génesis avala al gobierno, un comercio por rubro y algunos adultos.
    let boot_ids: Vec<AccountId> = std::iter::once(gov)
        .chain(by_kind.iter().filter_map(|ids| ids.first().map(|&b| biz[b].id)))
        .chain((0..5.min(n_ad)).map(|k| adults[k * 97 % n_ad].id))
        .collect();

    let months = sc.years * 12 + g.warmup_months;
    // Gradualidad: momento de entrada a DL de cada cuenta (RNG aparte; con ramp = 0 todas en 0).
    let mut t_ad = vec![0.0f64; s.len()];
    if job.ramp > 0.0 && is_dl {
        let mut arng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x72616d70);
        for id in adults.iter().map(|a| a.id).chain(biz.iter().map(|b| b.id)) {
            t_ad[id as usize] = arng.random::<f64>() * job.ramp;
        }
        if job.circ > 0.0 {
            // Círculos: cada rubro entra junto, y sus empleados con él.
            let tk: Vec<f64> = sc.kinds.iter().map(|_| arng.random::<f64>() * job.ramp).collect();
            for b in &biz {
                t_ad[b.id as usize] = tk[b.kind];
            }
            for a in &adults {
                if let Some(&bi) = a.employer.and_then(|e| ix.get(&e)) {
                    t_ad[a.id as usize] = tk[biz[bi].kind];
                }
            }
        }
        for &id in &boot_ids {
            t_ad[id as usize] = 0.0;
        }
    }
    if circ_mode && is_dl {
        // v3: fuera del círculo nunca se entra. Con `circ_cons` todos los adultos tienen cuenta como consumidores.
        let inf = f64::INFINITY;
        t_ad[gov as usize] = inf;
        for (bi, b) in biz.iter().enumerate() {
            if !in_circ[bi] {
                t_ad[b.id as usize] = inf;
            }
        }
        for (ai, a) in adults.iter().enumerate() {
            if !member[ai] && job.circ_cons <= 0.0 {
                t_ad[a.id as usize] = inf;
            }
        }
    }
    let boot_ids: Vec<AccountId> = boot_ids.into_iter().filter(|&id| t_ad[id as usize].is_finite()).collect();
    // v3: capital humano. Gasto del año en curso, historia anual, ganancia de ingreso (β × años maduros por hijo) y
    // costo de un año-escolar adicional (se fija al cerrar el calentamiento).
    let mut hk_cur = vec![0.0f64; n_hh];
    let mut hk_hist: Vec<Vec<f64>> = Vec::new();
    let mut hk_gain = vec![0.0f64; n_hh];
    let mut hk_c = 0.0f64;
    let kids: Vec<f64> = (0..n_hh).map(|h| (hh_size[h] - hh_adults[h].len() as f64).max(1.0)).collect();
    // v4: reciprocidad (DESIGN §8b.7). Por cuenta: aporte e ingreso propio del mes, sus medias móviles, el recibo
    // potencial como dueña (W sin f), la meta a* y el factor f vigente; adhesión (respuesta) y `wage_dist` propio.
    let rc_on = job.recip > 0.0 && is_dl;
    // v5: salida de DL (sin círculo) y seguimiento de medias móviles (también con la regla apagada, para la salida).
    let exit_on = g.dl_exit > 0.0 && is_dl && !circ_mode;
    let track = rc_on || exit_on;
    let scope = job.rc_scope.round() as i32;
    let rc_k = job.rc_k.max(1e-9);
    let fof = |ab: f64, t: f64| if t <= 0.0 { 1.0 } else { (ab / t).min(1.0).max(0.0).powf(rc_k).max(job.recip_fmin) };
    // ∂f/∂ā (0 si ya cumple la meta o si f está en el piso).
    let dfda = |ab: f64, t: f64| if t <= 0.0 || ab >= t || (ab / t).max(0.0).powf(rc_k) <= job.recip_fmin { 0.0 } else { rc_k * (ab / t).max(0.0).powf(rc_k - 1.0) / t };
    let na = s.len();
    let rc_alpha = 1.0 - 0.5f64.powf(1.0 / job.recip_half.max(1e-9));
    let (mut rc_d, mut rc_i) = (vec![0.0f64; na], vec![0.0f64; na]);
    let (mut ema_d, mut ema_i, mut ema_pot) = (vec![0.0f64; na], vec![0.0f64; na], vec![0.0f64; na]);
    let mut rc_seen = vec![false; na];
    let mut rc_dm = vec![0.0f64; biz.len()]; // distribuible del mes (comercios) y su media móvil
    let mut ema_dist = vec![0.0f64; biz.len()];
    let mut rc_f = vec![1.0f64; na];
    let mut rc_t = vec![0.0f64; na];
    let mut rc_subj = vec![false; na];
    let mut rc_astar = 0.0f64;
    let mut comply = vec![false; na];
    let mut rc_rd = vec![(1.0f64, 1.0f64); biz.len()]; // (r_d, r_w) del último mes
    let mut wdi = vec![wd; n_ad];
    let mut rrng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x7265636970);
    let u_rc: Vec<f64> = (0..na).map(|_| rrng.random::<f64>()).collect();
    // v5: ā vigente, grupo de destino de cada cuenta (0–4 quintil del hogar, 5 sin ingreso propio, 6 comercio,
    // 7 gobierno y empresas públicas, 8 exterior) y quintil de cada hogar (del último año).
    let mut rc_ab = vec![0.0f64; na];
    let owners: Vec<usize> = {
        let mut v: Vec<usize> = biz.iter().filter_map(|b| b.owner).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let mut hh_q = vec![0usize; n_hh];
    let mut grp = vec![8u8; na];
    grp[gov as usize] = 7;
    for b in &biz {
        grp[b.id as usize] = if b.owner.is_some() { 6 } else { 7 };
    }
    grp[prov_dom as usize] = 6;
    // Ingreso disponible por rubro (empleados y dueños de cada rubro; el último índice es el gobierno).
    let nk = sc.kinds.len();
    let mut attach: Vec<Option<usize>> = adults.iter().map(|a| a.employer.and_then(|e| if e == gov { Some(nk) } else { ix.get(&e).map(|&bi| biz[bi].kind) })).collect();
    for b in &biz {
        if let Some(o) = b.owner {
            attach[o] = Some(b.kind);
        }
    }
    let n_attach: Vec<f64> = (0..=nk).map(|k| attach.iter().filter(|&&x| x == Some(k)).count() as f64).collect();
    let mut kinc = vec![0.0f64; nk + 1];
    // v2: ciclo político (RNG aparte). pol[t] = 1 si el impuesto rige en el período t de 4 años.
    let mut prng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x706f6c);
    let pol: Vec<f64> = (0..sc.years / 4 + 2).map(|t| if t == 0 || prng.random::<f64>() >= job.repeal { 1.0 } else { 0.0 }).collect();
    let base_regime = regime;
    // Automatización: umbral de cada empleado privado (RNG aparte); se reemplaza cuando auto·t/years lo supera.
    let mut xrng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x6167656e74);
    let u_auto: Vec<f64> = adults.iter().map(|a| if a.employer.is_some_and(|e| e != gov) { xrng.random::<f64>() } else { 2.0 }).collect();
    let mut displaced = vec![false; n_ad];
    let (mut w_ref, mut w_last) = (0.0f64, 0.0f64);
    let mut gov_extra = 0.0f64; // utilidad pública y cascada del gobierno, que gasta el mes siguiente
    let mut series = String::new();
    // Ingreso per cápita por hogar en el año 0 y el último, y ventas de los comercios de cada hogar (H3/H4).
    let (mut pc0, mut pc_last, mut own) = (Vec::new(), Vec::new(), vec![0.0f64; n_hh]);
    let t0 = Instant::now();
    // Acumuladores anuales.
    let mut acc = YearAcc { inc_h: vec![0.0; n_hh], rd_g: vec![0.0; 9], rd_l: vec![0.0; 9], ..Default::default() };
    let mut pov_line = 0.0f64;
    let mut unearned = vec![0.0f64; n_ad]; // ingreso no ganado del mes (cascada + devolución), para M4
    let mut r_wage = vec![1.0f64; n_ad];
    let mut median_inc = 0.0f64; // mediana mensual del ingreso de adultos antes de impuesto (régimen prog)
    // Microemprendimientos: qué hogares tienen proyecto (RNG aparte, para no alterar la población), capital y escala.
    let mut mrng = ChaCha8Rng::seed_from_u64(job.seed ^ 0x6d6963726f);
    let has_micro: Vec<bool> = (0..n_hh).map(|_| mrng.random::<f64>() < job.micro).collect();
    let mut mk = vec![0.0f64; n_hh];
    let (mut m_kstar, mut m_a) = (0.0f64, 0.0f64);
    let m_req = g.r_loan + g.micro_delta;

    for month in 0..months {
        let active = month >= g.warmup_months;
        // Saliencia del mes: θ0 del régimen, que converge a 1 si los agentes aprenden.
        // `sal_shift` y `sal_wage` > 0 dan un θ0 propio a la elusión y al sueldo, con el mismo aprendizaje.
        let ya = month.saturating_sub(g.warmup_months) as f64 / 12.0;
        let learn = |th0: f64| if job.half > 0.0 && active { 1.0 - (1.0 - th0) * 0.5f64.powf(ya / job.half) } else { th0 };
        // Percepción por referencia: el exceso de la cuña sobre su media móvil se ve entero.
        let shock = if job.adapt > 0.0 && w_last > 1e-9 { ((w_last - w_ref - job.jnd).max(0.0) / w_last).min(1.0) } else { 0.0 };
        let up = |t: f64| t + (1.0 - t) * shock;
        let th = up(learn(if is_dl { job.sal } else { job.sal_tax }));
        let th_s = if job.sal_shift > 0.0 { up(learn(job.sal_shift)) } else { th };
        let th_w = if job.sal_wage > 0.0 { up(learn(job.sal_wage)) } else { th };
        // v3: salida del círculo, una vez por año desde el segundo año activo. Sale el comercio cuyo dueño ve una cuña
        // `circ_exit` × θ_shift·(1 − r) mayor que su umbral, y (canal wd) el empleado que se cambia a un comercio de
        // afuera por la misma regla con la cuña sobre su sueldo. Lo que ya recibió en DL lo conserva.
        if circ_mode && job.circ_exit > 0.0 && active && month > g.warmup_months && (month - g.warmup_months) % 12 == 0 {
            for bi in 0..biz.len() {
                if in_circ[bi] && biz[bi].owner.is_some() && job.circ_exit * (1.0 - perceived(biz[bi].r_owner, th_s)) > u_exit[bi] {
                    in_circ[bi] = false;
                    firms_exited += 1;
                    if is_dl {
                        t_ad[biz[bi].id as usize] = f64::INFINITY;
                    }
                }
            }
            if is_dl && wd > 0.0 {
                let outside: Vec<usize> = (0..biz.len()).filter(|&bi| !in_circ[bi] && biz[bi].owner.is_some()).collect();
                let ocum: Vec<f64> = outside
                    .iter()
                    .scan(0.0, |a, &bi| {
                        *a += biz[bi].pop;
                        Some(*a)
                    })
                    .collect();
                if !outside.is_empty() {
                    for ai in 0..n_ad {
                        let Some(&bi) = adults[ai].employer.and_then(|e| ix.get(&e)) else { continue };
                        if in_circ[bi] && !displaced[ai] && job.circ_exit * (1.0 - perceived(r_wage[ai], th_w)) > u_wexit[ai] {
                            let nb = outside[pick(&ocum, urng.random())];
                            staff[bi].retain(|&i| i != ai);
                            staff[nb].push(ai);
                            adults[ai].employer = Some(biz[nb].id);
                            workers_moved += 1;
                        }
                    }
                }
            }
        }
        // v4: adhesión anual a la reciprocidad (irreversible) y `wage_dist` propio de quien adhiere.
        if rc_on && dl_on && job.recip_resp > 0.0 && month > g.warmup_months && (month - g.warmup_months) % 12 == 0 {
            let p_of = |m: f64| g.recip_pmax.min(job.recip_resp * (m - 1.0).max(0.0));
            for a in &adults {
                let id = a.id as usize;
                if comply[id] || !rc_subj[id] || ema_i[id] <= 1e-9 || rc_f[id] >= 0.999 || rc_t[id] <= 0.0 {
                    continue;
                }
                let ho = s.holding(a.id, a.id).w as f64 / U as f64;
                let inc = ema_i[id];
                let tt = (g.recip_over * rc_t[id] * inc).min(inc);
                let fnew = fof(tt / inc, rc_t[id]);
                let ben = ho * (fnew - rc_f[id]).max(0.0) * ema_pot[id];
                let cost = (1.0 - ho) * (tt - ema_d[id]).max(0.0);
                let m = if cost > 1e-12 { ben / cost } else { f64::INFINITY };
                if u_rc[id] < p_of(m) {
                    comply[id] = true;
                }
            }
            for (bi, b) in biz.iter().enumerate() {
                let id = b.id as usize;
                if b.owner.is_none() || comply[id] || !rc_subj[id] || ema_i[id] <= 1e-9 || rc_f[id] >= 0.999 || rc_t[id] <= 0.0 {
                    continue;
                }
                let sb = s.holding(b.id, b.id).w as f64 / U as f64;
                let inc = ema_i[id];
                let tt = (g.recip_over * rc_t[id] * inc).min(ema_dist[bi]);
                if tt <= ema_d[id] {
                    continue; // no puede subir su tasa: lo distribuible ya está declarado
                }
                let fnew = fof(tt / inc, rc_t[id]);
                // v5, alcance 2: el dueño hereda f y también recupera lo suyo como dueña.
                let own = if scope == 2 { let o = adults[b.owner.unwrap()].id; s.holding(o, o).w as f64 / U as f64 * ema_pot[o as usize] } else { 0.0 };
                let ben = (fnew - rc_f[id]).max(0.0) * (sb * ema_pot[id] + own);
                let cost = (rc_rd[bi].1 - rc_rd[bi].0).max(0.0) * (tt - ema_d[id]);
                let m = if cost > 1e-12 { ben / cost } else { f64::INFINITY };
                if u_rc[id] < p_of(m) {
                    comply[id] = true;
                }
            }
            for (ai, a) in adults.iter().enumerate() {
                if comply[a.id as usize] {
                    wdi[ai] = wd.max(g.recip_over * rc_t[a.id as usize]).min(1.0);
                }
            }
        }
        // v5: salida anual de DL. Cuña percibida de declarar/repartir menos lo que la cuenta del comercio recibe como
        // dueña (con su f), sobre lo distribuible.
        if exit_on && dl_on && month > g.warmup_months && (month - g.warmup_months) % 12 == 0 {
            for bi in 0..biz.len() {
                let b = &biz[bi];
                if !in_circ[bi] || b.owner.is_none() || ema_dist[bi] <= 1e-9 {
                    continue;
                }
                let id = b.id as usize;
                let sb = s.holding(b.id, b.id).w as f64 / U as f64;
                let r_ex = if g.exit_avg > 0.0 { b.r_avg } else { b.r_owner };
                let w = th_s * (1.0 - r_ex) - sb * rc_f[id] * ema_pot[id] / ema_dist[bi];
                if g.dl_exit * w.max(0.0) > u_exit[bi] {
                    in_circ[bi] = false;
                    firms_exited += 1;
                    t_ad[id] = f64::INFINITY;
                }
            }
        }
        let pol_f = if active { pol[(ya / 4.0) as usize] } else { 1.0 };
        let regime = scaled(base_regime, pol_f * if job.ramp > 0.0 { (ya / job.ramp).min(1.0) } else { 1.0 });
        // v2: preferencia de compra por comercios ya en DL.
        let buy_cum: Vec<Vec<f64>> = if job.buy_pref > 0.0 && (job.ramp > 0.0 || circ_mode) && dl_on {
            by_kind
                .iter()
                .map(|ids| {
                    ids.iter()
                        .scan(0.0, |a, &b| {
                            *a += biz[b].pop * if ya >= t_ad[biz[b].id as usize] { 1.0 + job.buy_pref } else { 1.0 };
                            Some(*a)
                        })
                        .collect()
                })
                .collect()
        } else {
            Vec::new()
        };
        // v3: con círculo parcial la preferencia es solo de quien tiene cuenta, y también mueve gasto entre rubros:
        // el peso del rubro sube ×(1 + buy_pref × fracción de su popularidad en DL).
        let kind_cum: Vec<f64> = if !buy_cum.is_empty() && circ_mode {
            sc.kinds
                .iter()
                .enumerate()
                .scan(0.0, |acc, (k, kd)| {
                    let tot = pop_cum[k].last().copied().unwrap_or(0.0);
                    *acc += if tot > 0.0 { kd.spend_share * buy_cum[k].last().copied().unwrap_or(0.0) / tot } else { 0.0 };
                    Some(*acc)
                })
                .collect()
        } else {
            Vec::new()
        };
        let adopted = |x: AccountId, y: AccountId| ya >= t_ad[x as usize].max(t_ad[y as usize]);
        if job.auto > 0.0 && active {
            let lvl = job.auto * (ya / sc.years as f64).min(1.0);
            for ai in 0..n_ad {
                displaced[ai] = u_auto[ai] < lvl;
            }
        }
        if active && !dl_on && is_dl {
            dl_on = true;
            for &id in &boot_ids {
                s.exchange(genesis, id, 0, 0).unwrap();
            }
        }
        // Sueldos: relación empleador-empleado (y dueño-comercio) en DL.
        if dl_on {
            for (ai, a) in adults.iter().enumerate() {
                if let Some(e) = a.employer {
                    ex(&mut s, adopted(e, a.id) && !displaced[ai], e, a.id, 0);
                }
            }
            for b in &biz {
                if let Some(o) = b.owner {
                    ex(&mut s, !(circ_mode || exit_on) || adopted(b.id, adults[o].id), b.id, adults[o].id, 0);
                }
            }
            // Importaciones: una relación mensual con el proveedor externo del rubro.
            for b in &biz {
                if sc.kinds[b.kind].import_share > 0.0 && b.sales_ann > 0.0 {
                    ex(&mut s, adopted(b.id, suppliers[b.kind]), b.id, suppliers[b.kind], x_ag);
                }
            }
            // v2: cada comercio que usa agentes intercambia con su proveedor (local y externo en DL).
            if job.agent_cut > 0.0 && (job.agent_dom > 0.0 || job.agent_pref > 0.0) {
                for (bi, b) in biz.iter().enumerate() {
                    if staff[bi].iter().any(|&i| displaced[i]) {
                        if job.agent_dom > 0.0 {
                            ex(&mut s, adopted(b.id, prov_dom), b.id, prov_dom, x_ag);
                        }
                        if job.agent_pref > 0.0 && job.agent_dom < 1.0 {
                            ex(&mut s, adopted(b.id, prov_for), b.id, prov_for, x_ag);
                        }
                    }
                }
            }
        }
        // Inversión del mes pasado ya decidida: se compra a lo largo del mes.
        let mut sales = vec![0.0f64; biz.len()];
        let ppd = sc.hh.purchases_per_adult_day;
        for _day in 0..30 {
            for (ai, a) in adults.iter().enumerate() {
                let c = poisson(&mut rng, ppd);
                if c == 0 || budget[ai] <= 0.0 {
                    continue;
                }
                let amt = budget[ai] / ppd;
                for _ in 0..c {
                    let pref = !buy_cum.is_empty() && (!circ_mode || ya >= t_ad[a.id as usize]);
                    let k = pick(if pref && !kind_cum.is_empty() { &kind_cum } else { &spend_cum }, rng.random());
                    let b = by_kind[k][pick(if pref { &buy_cum[k] } else { &pop_cum[k] }, rng.random())];
                    sales[b] += amt;
                    ex(&mut s, dl_on && adopted(a.id, biz[b].id), a.id, biz[b].id, x_ag);
                }
            }
            if gov_total > 0.0 {
                let gp = sc.gov.purchases / 360.0 + gov_extra / 30.0;
                for (k, kd) in sc.kinds.iter().enumerate() {
                    if kd.gov_share <= 0.0 || by_kind[k].is_empty() {
                        continue;
                    }
                    let amt = gp * kd.gov_share / gov_total / 3.0;
                    for _ in 0..3 {
                        let b = by_kind[k][pick(&pop_cum[k], rng.random())];
                        sales[b] += amt;
                        ex(&mut s, dl_on && adopted(gov, biz[b].id), gov, biz[b].id, x_ag);
                    }
                }
            }
        }
        // Compras de inversión (decididas abajo, el mes anterior) a constructoras locales.
        if let Some(k) = inv_k {
            let total = acc.inv_spend_pending * g.inv_local;
            acc.inv_spend_pending = 0.0;
            if total > 0.0 {
                for _ in 0..20 {
                    let b = by_kind[k][pick(&pop_cum[k], rng.random())];
                    sales[b] += total / 20.0;
                }
            }
        }

        // ---------- Cierre del mes ----------
        // M4: horas medias del personal de cada comercio.
        let lbar: Vec<f64> = staff
            .iter()
            .map(|st| {
                let h: Vec<f64> = st.iter().filter(|&&i| !displaced[i]).map(|&i| adults[i].ell).collect();
                if h.is_empty() { 1.0 } else { h.iter().sum::<f64>() / h.len() as f64 }
            })
            .collect();
        // Sueldo que los agentes ahorran a cada comercio este mes.
        let saved: Vec<f64> = staff.iter().map(|st| st.iter().filter(|&&i| displaced[i]).map(|&i| adults[i].wage / 12.0).sum()).collect();
        // Ingreso del mes por adulto: de mercado (antes del régimen) y disponible.
        let mut market = vec![0.0f64; n_ad];
        let mut evaded = vec![0.0f64; n_ad]; // v6: utilidad del dueño fuera de la base de prog (anclaje)
        let mut disp = vec![0.0f64; n_ad];
        let mut profit = vec![0.0f64; s.len()]; // lo que entra a la cascada
        let mut fed_by_owner = vec![0.0f64; n_ad]; // lo que cada dueño pone en la cascada desde sus comercios
        let mut div_pool = 0.0f64;
        for (ai, a) in adults.iter().enumerate() {
            let w = if displaced[ai] { 0.0 } else { a.wage * a.ell / 12.0 };
            market[ai] += w;
            acc.wages += w;
            let wdv = wdi[ai];
            if dl_on {
                rc_i[a.id as usize] += w;
            }
            if dl_on && wdv > 0.0 && a.employer.is_some_and(|e| !(circ_mode || exit_on) || adopted(e, a.id)) {
                disp[ai] += w * (1.0 - wdv);
                profit[a.id as usize] += w * wdv;
                rc_d[a.id as usize] += w * wdv;
                acc.p_dep += w * wdv;
            } else {
                disp[ai] += w;
            }
        }
        // Firmas: utilidad, inversión, reparto.
        let mut gdp_m = 0.0f64;
        let mut interest_paid = 0.0f64;
        let mut inv_spend = 0.0f64;
        let mut declared_m = 0.0f64;
        let mut distributable_m = 0.0f64;
        let (mut rev_dom, mut rev_for_dl) = (0.0f64, 0.0f64); // v2: ingreso de los proveedores de agentes
        let mut bank_free = if supply { wealth.iter().sum::<f64>() - biz.iter().map(|b| b.debt).sum::<f64>() } else { f64::INFINITY };
        let mut order: Vec<usize> = (0..biz.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, rng.random_range(0..=i));
        }
        for &bi in &order {
            // v3: fuera del círculo el comercio no tiene régimen.
            let regime = if (circ_mode || exit_on) && !in_circ[bi] { Regime::None } else { regime };
            let kd = &sc.kinds[biz[bi].kind];
            let b = &mut biz[bi];
            let sl = sales[bi];
            b.sales_ann += (sl * 12.0 - b.sales_ann) / if month < 3 { 1.0 + month as f64 } else { 12.0 };
            // Utilidad bruta: margen + ahorro de importaciones, por horas del personal y esfuerzo del dueño.
            let gross_full = sl * (kd.margin + (kd.import_share - b.imp));
            let gross = gross_full * lbar[bi] * b.effort;
            let dep_extra = g.delta * (b.k - b.k0) / 12.0; // la depreciación de K0 ya está en el margen
            let int = g.r_loan * b.debt / 12.0;
            interest_paid += int;
            // Lo que se paga por los agentes: una parte a un proveedor local y otra al exterior (en DL, en parte a cuentas).
            let rev = saved[bi] * job.agent_cut;
            let ag = saved[bi] - rev;
            acc.agent += saved[bi];
            rev_dom += rev * job.agent_dom;
            rev_for_dl += rev * (1.0 - job.agent_dom) * if dl_on { job.agent_pref } else { 0.0 };
            let p = gross + ag - dep_extra - int;
            let va = sl * (1.0 - b.imp) - (gross_full - gross) - rev * (1.0 - job.agent_dom * sc.sweep.agent_margin);
            gdp_m += va;
            if circ_mode {
                if in_circ0[bi] {
                    acc.va_in0 += va;
                }
                if in_circ[bi] {
                    acc.va_in += va;
                    acc.sales_in += sl;
                }
            }
            if month + 1 == g.warmup_months {
                // Fin del calentamiento: capital inicial en el óptimo sin redistribución.
                b.k0 = (b.sales_ann * kd.import_share * g.phi / (g.rho + g.delta)).max(1.0);
                b.k = b.k0;
            }
            // M2: capital deseado y su financiamiento.
            let mut retained = 0.0;
            if active && b.k0 > 0.0 {
                let f = perceived(b.r_inv, th).max(1e-3).powf(eta);
                let kstar = (b.sales_ann * kd.import_share * g.phi * b.k0.powf(g.phi) * f / (g.rho + g.delta)).powf(1.0 / (1.0 + g.phi));
                let kmax = b.k0 * (1.0 / g.imp_floor).powf(1.0 / g.phi);
                let kstar = kstar.min(kmax);
                let want = ((kstar - b.k) / g.adj_years + g.delta * b.k).max(0.0) / 12.0;
                retained = (g.retain_max * p.max(0.0)).min((want - b.cash).max(0.0));
                b.cash += retained;
                let from_cash = b.cash.min(want);
                b.cash -= from_cash;
                let borrow = (want - from_cash).min(bank_free.max(0.0));
                bank_free -= borrow;
                b.debt += borrow;
                let inv = from_cash + borrow;
                b.k += inv - g.delta * b.k / 12.0;
                b.imp = (kd.import_share * (b.k0 / b.k).powf(g.phi)).clamp(kd.import_share * g.imp_floor, 0.95);
                // Gasto de inversión: el reemplazo de K0 ya está en los costos.
                inv_spend += (inv - g.delta * b.k0 / 12.0).max(0.0);
                if b.cash > 0.0 && b.debt > 0.0 {
                    let r = b.cash.min(b.debt);
                    b.cash -= r;
                    b.debt -= r;
                }
                acc.inv += inv;
            }
            let d = p - retained;
            if dl_on {
                // v5: la unidad 1 mide el aporte sobre lo distribuible (proxy de la utilidad) en vez de las ventas.
                rc_i[b.id as usize] += if job.rc_unit > 0.0 { d.max(0.0) } else { sl };
                rc_dm[bi] = d.max(0.0);
            }
            let Some(o) = b.owner else {
                // Empresa pública: en DL declara todo; si no, la utilidad va al gobierno.
                if dl_on && d > 0.0 && in_circ[bi] {
                    profit[b.id as usize] += d;
                    rc_d[b.id as usize] += d;
                } else {
                    gov_extra_next(&mut acc, d);
                }
                continue;
            };
            market[o] += d;
            if d <= 0.0 || !active {
                disp[o] += d;
                continue;
            }
            distributable_m += d;
            let (share_d, r_d, r_w) = match regime {
                Regime::None => (1.0, 1.0, 1.0),
                // v6: con anclaje se declara la fracción fija 1 − brecha; lo no declarado queda entero en el dueño.
                Regime::Dl { .. } if anchored => (1.0 - job.gap, fl + (1.0 - fl) * s.holding(b.id, b.id).w as f64 / U as f64, 1.0),
                Regime::Div { tau, .. } if anchored => (1.0 - job.gap, 1.0 - tau, 1.0),
                Regime::Prog { tau } if anchored => (1.0, 1.0 - tau * (1.0 - job.gap), 1.0 - tau * (1.0 - job.gap)),
                Regime::Dl { .. } => {
                    let sb = s.holding(b.id, b.id).w as f64 / U as f64;
                    let ho = s.holding(adults[o].id, adults[o].id).w as f64 / U as f64;
                    let rw = 1.0 - wdi[o] * (1.0 - ho);
                    let rd = fl + (1.0 - fl) * sb;
                    // v5: premio de la reciprocidad por peso declarado (estado estacionario de ā), percibido entero.
                    let id = b.id as usize;
                    let bonus = if rc_on && job.rc_mon > 0.0 && rc_subj[id] && ema_i[id] > 1e-9 {
                        let own = if scope == 2 { ho * ema_pot[adults[o].id as usize] } else { 0.0 };
                        (sb * ema_pot[id] + own) * dfda(rc_ab[id], rc_t[id]) / ema_i[id]
                    } else {
                        0.0
                    };
                    acc.bonus += bonus * d;
                    (if eps > 0.0 { ((perceived(rd, th_s) + bonus) / perceived(rw, th_s)).powf(eps).min(1.0) } else { 1.0 }, rd, rw)
                }
                Regime::Div { tau, .. } => (perceived(1.0 - tau, th_s).powf(eps), 1.0 - tau, 1.0),
                Regime::Prog { tau } => (1.0, 1.0 - tau, 1.0 - tau),
            };
            let mut decl = d * share_d;
            if job.cap > 0.0 && !anchored {
                // Tope al sueldo del dueño: lo que pase de cap × sueldo medio del rubro se declara.
                let cap_m = job.cap * kd.wage_mean / 12.0;
                decl = decl.max(d - cap_m);
            }
            if rc_on && comply[b.id as usize] && matches!(regime, Regime::Dl { .. }) && !anchored {
                // v4: el comercio adherido declara al menos over·a*·ventas (tope: lo distribuible).
                decl = decl.max((g.recip_over * rc_t[b.id as usize] * if job.rc_unit > 0.0 { d } else { sl }).min(d));
            }
            let share_d = if d > 0.0 { decl / d } else { 1.0 };
            let hidden = d - decl;
            declared_m += decl;
            match regime {
                Regime::Dl { .. } => {
                    // El retorno normal (ace) y el piso (fl) van directo al dueño; el resto entra a la cascada.
                    let normal = if ace { (ace_r * b.k / 12.0).min(decl) } else { 0.0 };
                    let keep = normal + fl * (decl - normal);
                    disp[o] += keep;
                    profit[b.id as usize] += decl - keep;
                    fed_by_owner[o] += decl - keep;
                    // v6: con anclaje lo no declarado es evasión, no sueldo: no pasa por `wage_dist`.
                    let wh = if anchored { 0.0 } else { wdi[o] };
                    disp[o] += hidden * (1.0 - wh);
                    profit[adults[o].id as usize] += hidden * wh;
                    rc_d[b.id as usize] += decl;
                    rc_i[adults[o].id as usize] += hidden;
                    rc_d[adults[o].id as usize] += hidden * wh;
                    acc.p_dep += hidden * wh;
                    acc.p_hid += hidden;
                    rc_rd[bi] = (r_d, r_w);
                    acc.decl_dl += decl;
                    acc.dist_dl += d;
                }
                Regime::Div { tau, ace } => {
                    let normal = if ace { (g.rho * b.k / 12.0).min(decl) } else { 0.0 };
                    div_pool += (decl - normal) * tau;
                    disp[o] += d - (decl - normal) * tau;
                }
                Regime::Prog { .. } if anchored => {
                    disp[o] += d;
                    evaded[o] += job.gap * d;
                }
                _ => disp[o] += d,
            }
            // Prog: el r del dueño depende de si está sobre la mediana; se ajusta abajo.
            b.r_owner = share_d * r_d + (1.0 - share_d) * r_w;
            // v6: con retorno normal parcial (r < ρ) solo la fracción r/ρ del retorno marginal de la inversión queda exenta.
            let (ace_any, a_inv) = match regime {
                Regime::Div { ace: true, .. } => (true, 1.0),
                Regime::Dl { .. } => (ace, ace_a),
                _ => (false, 0.0),
            };
            b.r_inv = if ace_any { share_d * (a_inv + (1.0 - a_inv) * r_d) + (1.0 - share_d) * r_w } else { b.r_owner };
            // v6: retención media; la parte normal sobre lo declarado queda entera en el dueño.
            let nfrac = match regime {
                Regime::Dl { .. } if ace && decl > 0.0 => (ace_r * b.k / 12.0).min(decl) / decl,
                Regime::Div { ace: true, .. } if decl > 0.0 => (g.rho * b.k / 12.0).min(decl) / decl,
                _ => 0.0,
            };
            b.r_avg = share_d * (nfrac + (1.0 - nfrac) * r_d) + (1.0 - share_d) * r_w;
        }
        acc.inv_spend_pending = inv_spend;
        acc.inv_spend += inv_spend;
        // v2: utilidad de los proveedores de agentes.
        let pi_d = sc.sweep.agent_margin * rev_dom;
        if pi_d > 0.0 && active {
            let o = prov_owner;
            market[o] += pi_d;
            match regime {
                Regime::Dl { .. } if dl_on => {
                    let keep = fl * pi_d;
                    disp[o] += keep;
                    profit[prov_dom as usize] += pi_d - keep;
                    fed_by_owner[o] += pi_d - keep;
                }
                Regime::Div { tau, .. } => {
                    div_pool += pi_d * tau;
                    disp[o] += pi_d * (1.0 - tau);
                }
                _ => disp[o] += pi_d,
            }
        }
        let pi_f = sc.sweep.agent_margin * rev_for_dl;
        if pi_f > 0.0 && dl_on {
            profit[prov_for as usize] += (1.0 - fl) * pi_f; // lo retenido por el dueño externo sale
        }
        acc.prov += pi_d + pi_f;

        // Cascada DL.
        let mut kept_to_adult = vec![0.0f64; n_ad];
        if dl_on {
            let kept = if track {
                let (kept, pot, lost, delta) = cascade_recip(&s, &profit, &rc_f, sc.dl.max_hops, g.cascade_tol);
                acc.rc_lost += lost;
                // v5: lo reasignado por f < 1, por grupo del primer receptor (ganancia y pérdida contra W sin f).
                if rc_on {
                    for a in &adults {
                        let id = a.id as usize;
                        grp[id] = if ema_i[id] > 1e-9 { hh_q[a.hh] as u8 } else { 5 };
                    }
                    for (id, &dv) in delta.iter().enumerate() {
                        let k = grp[id] as usize;
                        if dv > 0.0 {
                            acc.rd_g[k] += dv;
                        } else {
                            acc.rd_l[k] -= dv;
                        }
                    }
                }
                for b in biz.iter().filter(|b| b.owner.is_some()) {
                    acc.stick += s.holding(b.id, b.id).w as f64 / U as f64 * pot[b.id as usize];
                }
                for &o in &owners {
                    let oid = adults[o].id;
                    acc.stick_o += s.holding(oid, oid).w as f64 / U as f64 * pot[oid as usize];
                }
                // v4: medias móviles del aporte, el ingreso propio y el recibo potencial; luego a* y f del mes siguiente.
                for id in 0..na {
                    if !rc_seen[id] && rc_i[id] > 0.0 {
                        rc_seen[id] = true;
                        (ema_d[id], ema_i[id], ema_pot[id]) = (rc_d[id], rc_i[id], pot[id]);
                    } else if rc_seen[id] {
                        ema_d[id] += rc_alpha * (rc_d[id] - ema_d[id]);
                        ema_i[id] += rc_alpha * (rc_i[id] - ema_i[id]);
                        ema_pot[id] += rc_alpha * (pot[id] - ema_pot[id]);
                    }
                    rc_d[id] = 0.0;
                    rc_i[id] = 0.0;
                }
                for bi in 0..biz.len() {
                    ema_dist[bi] += if month == g.warmup_months { rc_dm[bi] - ema_dist[bi] } else { rc_alpha * (rc_dm[bi] - ema_dist[bi]) };
                }
                for id in 0..na {
                    rc_ab[id] = if ema_i[id] > 1e-9 { ema_d[id] / ema_i[id] } else { 0.0 };
                }
                if rc_on {
                    let abar = |id: usize| rc_ab[id];
                    let mut contrib: Vec<f64> = Vec::new();
                    let mut by_k: Vec<Vec<f64>> = vec![Vec::new(); nk];
                    for a in &adults {
                        let id = a.id as usize;
                        // v5: con alcance ≥ 1 las personas no están sujetas.
                        rc_subj[id] = scope == 0 && (ema_i[id] > 1e-9 || job.recip_noinc > 0.0);
                        if rc_subj[id] && ema_i[id] > 1e-9 && abar(id) > 1e-9 {
                            contrib.push(abar(id));
                        }
                    }
                    for (bi, b) in biz.iter().enumerate() {
                        let id = b.id as usize;
                        rc_subj[id] = ema_i[id] > 1e-9 && in_circ[bi];
                        if rc_subj[id] && abar(id) > 1e-9 {
                            contrib.push(abar(id));
                            by_k[b.kind].push(abar(id));
                        }
                    }
                    rc_astar = if contrib.is_empty() { 0.0 } else { median(&contrib) };
                    for a in &adults {
                        let id = a.id as usize;
                        rc_t[id] = rc_astar;
                        rc_f[id] = if rc_subj[id] { fof(abar(id), rc_astar) } else { 1.0 };
                    }
                    let kmed: Vec<f64> = by_k.iter().map(|v| if v.is_empty() { rc_astar } else { median(v) }).collect();
                    for b in &biz {
                        let id = b.id as usize;
                        rc_t[id] = if job.rc_fix > 0.0 { job.rc_fix } else if job.recip_ref > 0.0 { kmed[b.kind] } else { rc_astar };
                        rc_f[id] = if rc_subj[id] { fof(abar(id), rc_t[id]) } else { 1.0 };
                        // v5, alcance 2: el dueño hereda el f más bajo de sus comercios.
                        if scope == 2 && rc_subj[id] {
                            if let Some(o) = b.owner {
                                let oid = adults[o].id as usize;
                                rc_f[oid] = rc_f[oid].min(rc_f[id]);
                            }
                        }
                    }
                    // Proveedores externos: venden a la red y no reparten (ā = 0), salvo que estén exentos.
                    for &x in suppliers.iter().chain(std::iter::once(&prov_for)) {
                        rc_f[x as usize] = if g.recip_ext > 0.0 { fof(0.0, rc_astar) } else { 1.0 };
                    }
                }
                kept
            } else {
                cascade_all(&s, &profit, sc.dl.max_hops, g.cascade_tol)
            };
            let total: f64 = profit.iter().sum();
            let mut ext = 0.0;
            for (i, &kv) in kept.iter().enumerate() {
                let id = i as AccountId;
                if id == gov {
                    gov_extra_next(&mut acc, kv);
                } else if id == diaspora || suppliers.contains(&id) || id == genesis || id == prov_for {
                    ext += kv;
                }
            }
            for (ai, a) in adults.iter().enumerate() {
                kept_to_adult[ai] += kept[a.id as usize];
            }
            for b in &biz {
                match b.owner {
                    Some(o) => kept_to_adult[o] += kept[b.id as usize],
                    None => gov_extra_next(&mut acc, kept[b.id as usize]),
                }
            }
            kept_to_adult[prov_owner] += kept[prov_dom as usize];
            for ai in 0..n_ad {
                disp[ai] += kept_to_adult[ai];
            }
            acc.leak += ext;
            acc.cascade += total;
        }
        // Impuestos.
        let mut rebate = 0.0f64;
        match regime {
            Regime::Div { .. } if active => rebate = div_pool * (1.0 - job.tax_leak) / n_ad as f64,
            Regime::Prog { tau } if active => {
                let thr = median_inc;
                let mut rev = 0.0;
                for ai in 0..n_ad {
                    let t = tau * (market[ai] - evaded[ai] - thr).max(0.0);
                    disp[ai] -= t;
                    rev += t;
                }
                rebate = rev * (1.0 - job.tax_leak) / n_ad as f64;
                for b in biz.iter_mut() {
                    if let Some(o) = b.owner {
                        b.r_owner = if market[o] - evaded[o] > thr { 1.0 - tau * if anchored { 1.0 - job.gap } else { 1.0 } } else { 1.0 };
                        b.r_inv = b.r_owner;
                        b.r_avg = b.r_owner;
                    }
                }
            }
            _ => {}
        }
        {
            let mut m = market.clone();
            m.sort_unstable_by(f64::total_cmp);
            median_inc = m[n_ad / 2];
        }
        let mut received_h = vec![0.0f64; n_hh];
        for ai in 0..n_ad {
            disp[ai] += rebate;
            if let (Some(k), true) = (attach[ai], active) {
                kinc[k] += disp[ai];
            }
            received_h[adults[ai].hh] += (kept_to_adult[ai] - fed_by_owner[ai].min(kept_to_adult[ai])) + rebate;
            unearned[ai] = (kept_to_adult[ai] - fed_by_owner[ai].min(kept_to_adult[ai])) * (1.0 - job.earned) + rebate;
        }
        // Lo redistribuido: media diferencia absoluta entre ingreso de mercado y disponible.
        let moved: f64 = 0.5 * market.iter().zip(&disp).map(|(m, d)| (d - m).abs()).sum::<f64>();
        acc.moved += moved;
        acc.declared += declared_m;
        acc.distributable += distributable_m;
        // Retención de cada dueño (esfuerzo, mes siguiente).
        for b in biz.iter_mut() {
            b.effort = if active { perceived(b.r_owner, th).max(1e-3).powf(job.er) } else { 1.0 };
        }
        if job.adapt > 0.0 && active {
            let (mut num, mut den) = (0.0f64, 0.0f64);
            for b in biz.iter().filter(|b| b.owner.is_some()) {
                num += (1.0 - b.r_owner) * (b.sales_ann + 1e-9);
                den += b.sales_ann + 1e-9;
            }
            let w = num / den.max(1e-9);
            w_ref += (w - w_ref) / (12.0 * job.adapt);
            w_last = w;
        }
        // M4: tasa sobre el sueldo y horas.
        for (ai, a) in adults.iter_mut().enumerate() {
            r_wage[ai] = match regime {
                Regime::Dl { .. } if dl_on && a.employer.is_some_and(|e| !(circ_mode || exit_on) || t_ad[e as usize].is_finite()) => 1.0 - wdi[ai] * (1.0 - s.holding(a.id, a.id).w as f64 / U as f64),
                Regime::Prog { tau } if active && market[ai] > median_inc => 1.0 - tau,
                _ => 1.0,
            };
            if a.wage > 0.0 && active {
                let target = perceived(r_wage[ai], th_w).powf(g.e_lab) * (1.0 + unearned[ai].max(0.0) * 12.0 / a.wage).powf(-g.e_inc);
                a.ell = (0.8 * a.ell + 0.2 * target).clamp(0.3, 1.0);
            }
        }
        // M5: hogares. Interés de las firmas a los depósitos.
        let wsum: f64 = wealth.iter().sum::<f64>().max(1e-9);
        let mut yh = vec![0.0f64; n_hh];
        for h in 0..n_hh {
            yh[h] = hh_adults[h].iter().map(|&i| disp[i]).sum::<f64>() + (remit[h] + transfer) / 12.0 + interest_paid * wealth[h] / wsum;
        }
        // Microemprendimientos: al cerrar el calentamiento se fija la escala; después producen e invierten.
        if job.micro > 0.0 && month + 1 == g.warmup_months {
            m_kstar = g.micro_k * 12.0 * yh.iter().sum::<f64>() / n_hh as f64;
            m_a = m_req * m_kstar.powf(1.0 - g.micro_alpha) / g.micro_alpha;
            for h in (0..n_hh).filter(|&h| has_micro[h]) {
                mk[h] = m_kstar.min(g.micro_wealth * wealth[h].max(0.0));
                wealth[h] -= mk[h];
            }
        }
        let mut micro_m = 0.0f64;
        if job.micro > 0.0 && active {
            for h in (0..n_hh).filter(|&h| has_micro[h]) {
                let y = m_a * mk[h].powf(g.micro_alpha) / 12.0;
                yh[h] += y;
                micro_m += y;
            }
        }
        // v3: capital humano. El ingreso extra de la escolaridad madura es producción nueva (como el microemprendimiento):
        // suma al PIB y al ingreso del hogar.
        if job.hk > 0.0 && month + 1 == g.warmup_months {
            hk_c = g.hk_cost * 12.0 * (0..n_hh).map(|h| yh[h] / hh_size[h]).sum::<f64>() / n_hh as f64;
        }
        let mut hk_m = 0.0f64;
        if job.hk > 0.0 && active {
            let earn: Vec<f64> = (0..n_hh)
                .map(|h| {
                    hh_adults[h].iter().filter(|&&i| !displaced[i]).map(|&i| adults[i].wage * adults[i].ell / 12.0).sum::<f64>()
                        + if has_micro[h] { m_a * mk[h].powf(g.micro_alpha) / 12.0 } else { 0.0 }
                })
                .collect();
            let mean_ad = earn.iter().sum::<f64>() / n_ad as f64;
            for h in 0..n_hh {
                if hk_gain[h] > 0.0 {
                    let y = hk_gain[h] * ((1.0 - job.hk_base) * earn[h] + job.hk_base * mean_ad * hh_adults[h].len() as f64);
                    yh[h] += y;
                    hk_m += y;
                }
            }
        }
        let mut ord: Vec<usize> = (0..n_hh).collect();
        ord.sort_by(|&a, &b| (yh[a] / hh_size[a]).total_cmp(&(yh[b] / hh_size[b])));
        let mut cons_m = 0.0;
        for (r, &h) in ord.iter().enumerate() {
            let sv = save_of(r as f64 / n_hh as f64);
            if job.hk > 0.0 && active && (r as f64) < g.hk_q * n_hh as f64 {
                // Los quintiles bajos ponen `hk` de lo redistributivo en escolaridad/salud (es parte de su consumo).
                hk_cur[h] += job.hk * received_h[h].max(0.0);
                acc.hk_spend += job.hk * received_h[h].max(0.0);
            }
            let micro_on = has_micro[h] && active;
            if micro_on {
                mk[h] *= 1.0 - g.micro_delta / 12.0;
            }
            // `mpi` del ingreso redistributivo va directo al negocio mientras esté bajo el óptimo; no se consume.
            let direct = if micro_on { (job.mpi * received_h[h].max(0.0)).min((m_kstar - mk[h]).max(0.0)) } else { 0.0 };
            let c = ((1.0 - sv) * (yh[h] - direct).max(0.0) + g.wealth_mpc / 12.0 * wealth[h]).min((wealth[h] + yh[h] - direct).max(0.0));
            wealth[h] += yh[h] - c;
            cons_m += c;
            if micro_on {
                // Sin crédito: invierte solo de su riqueza, hasta el óptimo; el capital no se vende.
                let want = m_kstar.min(g.micro_wealth * (wealth[h] + mk[h]).max(0.0)).max(mk[h] + direct);
                let inv = (want - mk[h]).max(0.0).min(wealth[h].max(0.0));
                mk[h] += inv;
                wealth[h] -= inv;
                acc.micro_inv += inv;
            }
            for &i in &hh_adults[h] {
                budget[i] = g.local_share * c / hh_adults[h].len() as f64 / 30.0;
            }
        }
        let gov_wages: f64 = adults.iter().filter(|a| a.employer == Some(gov)).map(|a| a.wage * a.ell / 12.0).sum();
        acc.gdp += gdp_m + gov_wages + micro_m + hk_m;
        acc.hk += hk_m;
        acc.micro += micro_m;
        acc.cons += cons_m;
        acc.ell += adults.iter().filter(|a| a.wage > 0.0).map(|a| a.ell).sum::<f64>() / adults.iter().filter(|a| a.wage > 0.0).count().max(1) as f64;
        acc.months += 1;
        for h in 0..n_hh {
            acc.inc_h[h] += yh[h];
        }
        gov_extra = acc.gov_extra_next;
        acc.gov_extra_next = 0.0;

        // Muestra anual (el calentamiento es el año 0).
        let year_end = (month + 1 >= g.warmup_months) && ((month + 1 - g.warmup_months) % 12 == 0);
        if year_end {
            let year = (month + 1 - g.warmup_months) / 12;
            let pc: Vec<f64> = (0..n_hh).map(|h| (acc.inc_h[h] * 12.0 / acc.months as f64 + subsist[h]) / hh_size[h]).collect();
            {
                // v5: quintil de cada hogar para el registro de lo reasignado del año siguiente.
                let mut o: Vec<usize> = (0..n_hh).collect();
                o.sort_by(|&a, &b| pc[a].total_cmp(&pc[b]));
                for (r, &h) in o.iter().enumerate() {
                    hh_q[h] = (r * 5 / n_hh).min(4);
                }
            }
            let mut sorted = pc.clone();
            sorted.sort_unstable_by(f64::total_cmp);
            if pov_line == 0.0 {
                pov_line = 0.5 * sorted[n_hh / 2];
            }
            let k_tot: f64 = biz.iter().map(|b| b.k).sum();
            let k0_tot: f64 = biz.iter().map(|b| b.k0).sum::<f64>().max(1e-9);
            let debt: f64 = biz.iter().map(|b| b.debt).sum();
            let wealth_t: f64 = wealth.iter().sum();
            let sales_w: f64 = biz.iter().filter(|b| b.owner.is_some()).map(|b| b.sales_ann).sum::<f64>().max(1e-9);
            let r_own: f64 = biz.iter().filter(|b| b.owner.is_some()).map(|b| b.r_owner * b.sales_ann).sum::<f64>() / sales_w;
            let r_avg: f64 = biz.iter().filter(|b| b.owner.is_some()).map(|b| b.r_avg * b.sales_ann).sum::<f64>() / sales_w;
            let selfs: Vec<f64> = if dl_on { biz.iter().map(|b| s.holding(b.id, b.id).w as f64 / U as f64).collect() } else { vec![1.0] };
            let sc_ = annual(acc.months);
            let emp_in = adults.iter().enumerate().filter(|(ai, a)| !displaced[*ai] && a.employer.and_then(|e| ix.get(&e)).is_some_and(|&bi| in_circ[bi])).count();
            let v3 = format!(
                "\"hk\":{:.0},\"hk_spend\":{:.0},\"va_in0\":{:.0},\"va_in\":{:.0},\"sales_in\":{:.0},\"firms_in\":{},\"emp_in\":{emp_in},\"exited\":{firms_exited},\"moved_w\":{workers_moved},\"g_in\":{},\"g_out\":{},",
                acc.hk * sc_,
                acc.hk_spend * sc_,
                acc.va_in0 * sc_,
                acc.va_in * sc_,
                acc.sales_in * sc_,
                in_circ.iter().filter(|&&x| x).count(),
                sub_stats(&pc, &hh_in, true),
                sub_stats(&pc, &hh_in, false)
            );
            // v4: reciprocidad. Meta a*, cuentas con f < 1, adhesión, sueldo depositado, ingreso por rubro y Gini de los
            // hogares con algún adulto penalizado (f < 1) frente al resto.
            let v4 = if rc_on {
                let ad_s: Vec<usize> = adults.iter().map(|a| a.id as usize).filter(|&id| rc_subj[id] && ema_i[id] > 1e-9).collect();
                let bz_s: Vec<usize> = biz.iter().filter(|b| b.owner.is_some()).map(|b| b.id as usize).filter(|&id| rc_subj[id]).collect();
                let frac = |v: &[usize]| v.iter().filter(|&&id| rc_f[id] < 0.999).count() as f64 / v.len().max(1) as f64;
                let meanf = |v: &[usize]| v.iter().map(|&id| rc_f[id]).sum::<f64>() / v.len().max(1) as f64;
                let pen: Vec<bool> = (0..n_hh).map(|h| hh_adults[h].iter().any(|&i| rc_f[adults[i].id as usize] < 0.999)).collect();
                let kv: Vec<String> = (0..=nk).map(|k| format!("{:.0}", kinc[k] * sc_ / n_attach[k].max(1.0))).collect();
                let tb: Vec<f64> = biz.iter().filter(|b| b.owner.is_some() && rc_subj[b.id as usize]).map(|b| rc_t[b.id as usize]).collect();
                let ab_bz: Vec<f64> = biz.iter().filter(|b| b.owner.is_some() && rc_subj[b.id as usize]).map(|b| rc_ab[b.id as usize]).collect();
                let fo: Vec<f64> = biz.iter().filter_map(|b| b.owner).map(|o| rc_f[adults[o].id as usize]).collect();
                let jv = |v: &[f64]| v.iter().map(|x| format!("{:.0}", x * sc_)).collect::<Vec<_>>().join(",");
                format!(
                    "\"t_bz\":{:.4},\"ab_bz\":{:.4},\"fm_own\":{:.4},\"bonus\":{:.5},\"rd_g\":[{}],\"rd_l\":[{}],",
                    tb.iter().sum::<f64>() / tb.len().max(1) as f64,
                    ab_bz.iter().sum::<f64>() / ab_bz.len().max(1) as f64,
                    fo.iter().sum::<f64>() / fo.len().max(1) as f64,
                    acc.bonus / acc.dist_dl.max(1e-9),
                    jv(&acc.rd_g),
                    jv(&acc.rd_l)
                ) + &format!(
                    "\"astar\":{rc_astar:.4},\"f_ad\":{:.4},\"f_bz\":{:.4},\"fm_ad\":{:.4},\"fm_bz\":{:.4},\"cp_ad\":{},\"cp_bz\":{},\"n_ad_s\":{},\"n_bz_s\":{},\"wdep\":{:.4},\"rc_lost\":{:.0},\"kinc\":[{}],\"g_pen\":{},\"g_npen\":{},",
                    frac(&ad_s),
                    frac(&bz_s),
                    meanf(&ad_s),
                    meanf(&bz_s),
                    adults.iter().filter(|a| comply[a.id as usize]).count(),
                    biz.iter().filter(|b| comply[b.id as usize]).count(),
                    ad_s.len(),
                    bz_s.len(),
                    acc.p_dep / (acc.wages + acc.p_hid).max(1e-9),
                    acc.rc_lost * sc_,
                    kv.join(","),
                    sub_stats(&pc, &pen, true),
                    sub_stats(&pc, &pen, false)
                )
            } else {
                let kv: Vec<String> = (0..=nk).map(|k| format!("{:.0}", kinc[k] * sc_ / n_attach[k].max(1.0))).collect();
                format!("\"wdep\":{:.4},\"kinc\":[{}],", acc.p_dep / (acc.wages + acc.p_hid).max(1e-9), kv.join(","))
            };
            kinc = vec![0.0; nk + 1];
            let row = format!(
                "{{\"year\":{year},{v3}{v4}\"wages\":{:.0},\"agent\":{:.0},\"prov\":{:.0},\"gdp\":{:.0},\"cons\":{:.0},\"inv\":{:.0},\"inv_spend\":{:.0},\"k\":{:.4},\"debt\":{debt:.0},\"wealth\":{wealth_t:.0},\"ell\":{:.4},\"r_owner\":{r_own:.4},\"r_avg\":{r_avg:.4},\"self_med\":{:.4},\"declared\":{:.4},\"decl_dl\":{:.4},\"decl_in\":{:.4},\"stick\":{:.4},\"stick_o\":{:.4},\"moved\":{:.0},\"cascade\":{:.0},\"leak\":{:.0},\"micro\":{:.0},\"micro_k\":{:.0},\"nnz\":{},\"secs\":{:.0},\"inc\":{}}}",
                acc.wages * sc_,
                acc.agent * sc_,
                acc.prov * sc_,
                acc.gdp * sc_,
                acc.cons * sc_,
                acc.inv * sc_,
                acc.inv_spend * sc_,
                k_tot / k0_tot,
                acc.ell / acc.months as f64,
                median(&selfs),
                acc.declared / acc.distributable.max(1e-9),
                if acc.dist_dl > 0.0 { acc.decl_dl / acc.dist_dl } else { acc.declared / acc.distributable.max(1e-9) },
                if is_dl { acc.decl_dl / acc.distributable.max(1e-9) } else { acc.declared / acc.distributable.max(1e-9) },
                acc.stick / acc.distributable.max(1e-9),
                acc.stick_o / acc.distributable.max(1e-9),
                acc.moved * sc_,
                acc.cascade * sc_,
                acc.leak * sc_,
                acc.micro * sc_,
                mk.iter().sum::<f64>(),
                s.nnz(),
                t0.elapsed().as_secs_f64(),
                metrics(&pc, pov_line)
            );
            if year == 0 {
                pc0 = pc.clone();
                for b in &biz {
                    if let Some(o) = b.owner {
                        own[adults[o].hh] += b.sales_ann;
                    }
                }
            }
            pc_last = pc.clone();
            if job.hk > 0.0 && year > 0 {
                // Años-escolares por hijo comprados en cada año; maduran entre `hk_lag` y `hk_lag + hk_phase` años después.
                hk_hist.push(std::mem::replace(&mut hk_cur, vec![0.0; n_hh]));
                let t = year as f64;
                for h in 0..n_hh {
                    let (mut tot, mut mat) = (0.0f64, 0.0f64);
                    for (i, v) in hk_hist.iter().enumerate() {
                        let yrs = v[h] / hk_c.max(1e-9) / kids[h];
                        tot += yrs;
                        mat += yrs * ((t - (i as f64 + 0.5) - g.hk_lag) / g.hk_phase).clamp(0.0, 1.0);
                    }
                    hk_gain[h] = g.hk_beta * mat * if tot > g.hk_smax { g.hk_smax / tot } else { 1.0 };
                }
            }
            if !series.is_empty() {
                series.push(',');
            }
            series.push_str(&row);
            eprintln!("{}: año {year}, PIB {:.0}, K {:.3}, {:.0}s", file.display(), acc.gdp * sc_, k_tot / k0_tot, t0.elapsed().as_secs_f64());
            let pending = acc.inv_spend_pending;
            let gx = acc.gov_extra_next;
            acc = YearAcc::default();
            acc.inv_spend_pending = pending;
            acc.gov_extra_next = gx;
            acc.inc_h = vec![0.0; n_hh];
            acc.rd_g = vec![0.0; 9];
            acc.rd_l = vec![0.0; 9];
        }
    }
    let json = format!(
        "{{\"name\":\"{}\",\"regime\":\"{}\",\"eps_shift\":{eps},\"eta\":{eta},\"eps_real\":{},\"closure\":\"{}\",\"seed\":{},\"adults\":{n_ad},\"households\":{n_hh},\"businesses\":{},\"owner_cap\":{},\"salience\":{},\"sal_tax\":{},\"sal_half\":{},\"earned\":{},\"sal_shift\":{},\"sal_wage\":{},\"micro\":{},\"mpi\":{},\"circ_frac\":{},\"circ_cons\":{},\"circ_exit\":{},\"buy_pref\":{},\"hk\":{},\"hk_base\":{},\"recip\":{},\"recip_ref\":{},\"recip_fmin\":{},\"recip_resp\":{},\"recip_half\":{},\"recip_noinc\":{},\"recip_ext\":{},\"recip_v5\":\"{}\",\"dl_exit\":{},\"exit_avg\":{},\"anchor\":{},\"tax_gap\":{},\"kinds\":[{}],\"margins\":[{}],\"circ_kinds\":[{}],\"hin\":[{}],\"series\":[{series}],\"hh\":{{\"pc0\":{},\"pc\":{},\"own\":{}}}}}",
        sc.name,
        job.regime,
        job.er,
        job.closure,
        job.seed,
        biz.len(),
        job.cap,
        job.sal,
        job.sal_tax,
        job.half,
        job.earned,
        job.sal_shift,
        job.sal_wage,
        job.micro,
        job.mpi,
        job.circ_frac,
        job.circ_cons,
        job.circ_exit,
        job.buy_pref,
        job.hk,
        job.hk_base,
        job.recip,
        job.recip_ref,
        job.recip_fmin,
        job.recip_resp,
        job.recip_half,
        job.recip_noinc,
        g.recip_ext,
        job.rc_v5,
        if is_dl && !circ_mode { g.dl_exit } else { 0.0 },
        g.exit_avg,
        job.anchor,
        job.gap,
        sc.kinds.iter().map(|kd| format!("\"{}\"", kd.kind)).collect::<Vec<_>>().join(","),
        sc.kinds.iter().map(|kd| format!("{}", kd.margin)).collect::<Vec<_>>().join(","),
        sc.kinds.iter().enumerate().filter(|(k, _)| circ_mode && kind_in[*k]).map(|(_, kd)| format!("\"{}\"", kd.kind)).collect::<Vec<_>>().join(","),
        hh_in.iter().map(|&x| if x { "1" } else { "0" }).collect::<Vec<_>>().join(","),
        vec_json(&pc0),
        vec_json(&pc_last),
        vec_json(&own)
    );
    fs::write(format!("{}.json", file.display()), json).unwrap();
}

#[derive(Default)]
struct YearAcc {
    gdp: f64,
    cons: f64,
    inv: f64,
    inv_spend: f64,
    inv_spend_pending: f64,
    ell: f64,
    moved: f64,
    declared: f64,
    distributable: f64,
    cascade: f64,
    leak: f64,
    gov_extra_next: f64,
    months: usize,
    inc_h: Vec<f64>,
    micro: f64,
    micro_inv: f64,
    wages: f64,
    agent: f64,
    prov: f64,
    hk: f64,
    hk_spend: f64,
    va_in0: f64,
    va_in: f64,
    sales_in: f64,
    p_dep: f64,
    p_hid: f64,
    rc_lost: f64,
    /// v5: declarado y distribuible de los comercios en DL, premio mensual (× distribuible), recibo como dueña de los
    /// comercios (s_b·pot) y lo reasignado por grupo de destino (ganancia y pérdida).
    decl_dl: f64,
    dist_dl: f64,
    bonus: f64,
    stick: f64,
    stick_o: f64,
    rd_g: Vec<f64>,
    rd_l: Vec<f64>,
}

fn gov_extra_next(acc: &mut YearAcc, x: f64) {
    acc.gov_extra_next += x;
}

fn annual(months: usize) -> f64 {
    12.0 / months.max(1) as f64
}

/// Reparto en cascada (igual que en `economia.rs`), con tolerancia configurable.
fn cascade_all(s: &State, income: &[f64], max_hops: usize, tol: f64) -> Vec<f64> {
    let n = s.len();
    let mut kept = vec![0.0f64; n];
    let mut f: Vec<f64> = (0..n).map(|i| income.get(i).copied().unwrap_or(0.0)).collect();
    let total: f64 = f.iter().sum();
    if total <= 0.0 {
        return kept;
    }
    let u = U as f64;
    for _ in 0..max_hops {
        let mut next = vec![0.0f64; n];
        for (i, acc) in s.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                let fj = f[j as usize];
                if fj == 0.0 {
                    continue;
                }
                let share = fj * h.w as f64 / u;
                if j as usize == i {
                    kept[i] += share;
                } else {
                    next[i] += share;
                }
            }
        }
        f = next;
        if f.iter().sum::<f64>() < total * tol {
            break;
        }
    }
    for i in 0..n {
        kept[i] += f[i];
    }
    kept
}

/// v4: cascada con reciprocidad. La autopropiedad W[j][j] no cambia; el resto de la columna j se reparte entre los
/// demás dueños en proporción a W[i][j]·f_i (si nadie tiene f > 0, lo retiene j). Devuelve lo retenido, el recibo
/// potencial de cada cuenta como dueña (con f = 1, sobre los flujos efectivos) y lo reasignado por f < 1.
fn cascade_recip(s: &State, income: &[f64], f: &[f64], max_hops: usize, tol: f64) -> (Vec<f64>, Vec<f64>, f64, Vec<f64>) {
    let n = s.len();
    let mut kept = vec![0.0f64; n];
    let mut pot = vec![0.0f64; n];
    let mut delta = vec![0.0f64; n]; // v5: recibido como dueña con f menos lo que daría W sin f, por salto
    let mut lost = 0.0f64;
    let mut fl: Vec<f64> = (0..n).map(|i| income.get(i).copied().unwrap_or(0.0)).collect();
    let total: f64 = fl.iter().sum();
    if total <= 0.0 {
        return (kept, pot, 0.0, delta);
    }
    let u = U as f64;
    // Por columna: suma de pesos fuera de la diagonal, con y sin f.
    let (mut off, mut norm) = (vec![0.0f64; n], vec![0.0f64; n]);
    for (i, acc) in s.accounts.iter().enumerate() {
        for (&j, h) in &acc.holdings {
            if j as usize != i {
                off[j as usize] += h.w as f64;
                norm[j as usize] += h.w as f64 * f[i];
            }
        }
    }
    for _ in 0..max_hops {
        let mut next = vec![0.0f64; n];
        for j in 0..n {
            if fl[j] != 0.0 && norm[j] <= 0.0 {
                kept[j] += fl[j] * off[j] / u; // nadie más recibe: lo retiene j
                delta[j] += fl[j] * off[j] / u;
            } else if fl[j] != 0.0 {
                lost += fl[j] * (off[j] - norm[j]) / u;
            }
        }
        for (i, acc) in s.accounts.iter().enumerate() {
            for (&j, h) in &acc.holdings {
                let fj = fl[j as usize];
                if fj == 0.0 {
                    continue;
                }
                let w = h.w as f64;
                if j as usize == i {
                    kept[i] += fj * w / u;
                } else {
                    pot[i] += fj * w / u;
                    delta[i] -= fj * w / u;
                    let nj = norm[j as usize];
                    if nj > 0.0 {
                        let x = fj * off[j as usize] / u * w * f[i] / nj;
                        next[i] += x;
                        delta[i] += x;
                    }
                }
            }
        }
        fl = next;
        if fl.iter().sum::<f64>() < total * tol {
            break;
        }
    }
    for i in 0..n {
        kept[i] += fl[i];
    }
    (kept, pot, lost, delta)
}

/// Gini y media del ingreso per cápita de los hogares con `mask == inside`.
fn sub_stats(pc: &[f64], mask: &[bool], inside: bool) -> String {
    let mut x: Vec<f64> = pc.iter().zip(mask).filter(|p| *p.1 == inside).map(|p| *p.0).collect();
    if x.is_empty() {
        return "null".into();
    }
    x.sort_unstable_by(f64::total_cmp);
    format!("{{\"gini\":{:.6},\"mean\":{:.0},\"n\":{}}}", gini(&x), x.iter().sum::<f64>() / x.len() as f64, x.len())
}

fn vec_json(v: &[f64]) -> String {
    format!("[{}]", v.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(","))
}

fn median(v: &[f64]) -> f64 {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    x[x.len() / 2]
}

fn gini(x: &[f64]) -> f64 {
    let n = x.len() as f64;
    let sum: f64 = x.iter().sum();
    if sum <= 0.0 {
        return 0.0;
    }
    let weighted: f64 = x.iter().enumerate().map(|(i, &xi)| (i as f64 + 1.0) * xi).sum();
    (2.0 * weighted) / (n * sum) - (n + 1.0) / n
}

/// Métricas de desigualdad sobre ingreso per cápita, con línea de pobreza absoluta fija (50% de la mediana del año 0).
fn metrics(v: &[f64], pov_line: f64) -> String {
    let mut x = v.to_vec();
    x.sort_unstable_by(f64::total_cmp);
    let n = x.len();
    let sum: f64 = x.iter().sum::<f64>().max(1e-9);
    let mean = sum / n as f64;
    let share = |a: f64, b: f64| x[(a * n as f64) as usize..((b * n as f64) as usize).min(n)].iter().sum::<f64>() / sum;
    let (b20, t10) = (share(0.0, 0.2), share(0.9, 1.0));
    let pov = x.iter().filter(|&&y| y < pov_line).count() as f64 / n as f64;
    format!(
        "{{\"gini\":{:.6},\"mean\":{mean:.0},\"p10\":{:.0},\"p50\":{:.0},\"p90\":{:.0},\"b20\":{b20:.4},\"t10\":{t10:.4},\"pov\":{pov:.4}}}",
        gini(&x),
        x[n / 10],
        x[n / 2],
        x[n * 9 / 10]
    )
}

"""Resumen de los grids v4 (reciprocidad, DESIGN §8b.7 / §10-Q29): crec_v4_recip, crec_v4_recip_sens, crec_v4_recip_ext.
Base: `none` con la misma semilla. Horizonte H = último año (20):
  d_gdp  = PIB acumulado años 1..H vs base (%);   d_gini = Gini año H − base;   cost = d_gdp/(100·d_gini)
  (positivo = cuesta PIB por punto de Gini, la misma definición de §9c/§9d);   lvl = PIB del año H vs base (%).
Contra la misma variante DL sin la regla (mismo θ y semilla): rr_gdp = ΔPIB acumulado (%), rr_gini = ΔGini;
  rr_cost = rr_gdp/(100·rr_gini) (costo marginal de la regla por punto de Gini que agrega; si rr_gini > 0 la regla
  sube la desigualdad).
Regla: decl = utilidad declarada / distribuible (media años 1..H); wdep = sueldo depositado en la dirección de
  distribución / sueldo (media años 1..H); astar = meta a* de la red (año H); f_ad / f_bz = fracción de personas con
  ingreso / comercios con dueño con f < 1 (año H); fm_* = f medio; cp_ad / cp_bz = fracción que adhirió (año H);
  lost = lo reasignado por f < 1 / lo repartido en cascada (media); leak = fuga al exterior / cascada (media).
Rubros: inc_lo = ingreso disponible medio de adultos (empleados y dueños) del rubro de menor margen, acumulado años
  1..H, vs base (%); inc_hi = ídem del rubro de mayor margen; rr_lo / rr_hi = ídem vs la misma DL sin regla.
Dentro/fuera: g_pen / g_npen = Gini año H de hogares con algún adulto con f < 1 / del resto.
Uso: python analysis/v4.py runs/crec_v4_recip [runs/crec_v4_recip_sens ...]
"""
import json, sys
from pathlib import Path
import numpy as np
import pandas as pd


def variant(reg):
    if reg.startswith("dl"):
        return "dl_wd" if float(reg.split(":")[3]) > 0 else "dl_piso"
    return reg


def load(run):
    rows = []
    for f in sorted(run.glob("*.json")):
        d = json.loads(f.read_text())
        s = d["series"]
        H = len(s) - 1
        m = d.get("margins") or []
        kinds = d.get("kinds") or []
        priv = [k for k, n in enumerate(kinds) if n != "empresas_publicas"]
        lo = min(priv, key=lambda k: m[k]) if priv else None
        hi = max(priv, key=lambda k: m[k]) if priv else None
        yrs = s[1:H + 1]
        mean = lambda key: float(np.mean([x.get(key, 0.0) for x in yrs]))
        casc = sum(x.get("cascade", 0) for x in yrs)
        r = dict(grid=run.name, regime=d["regime"], var=variant(d["regime"]), seed=d["seed"],
                 sal=d["salience"] if d["regime"].startswith("dl") else 1.0,
                 rc=d.get("recip", 0.0), ref=d.get("recip_ref", 0.0), fm=d.get("recip_fmin", 0.0), rs=d.get("recip_resp", 0.0),
                 rh=d.get("recip_half", 6.0) if d.get("recip", 0.0) > 0 else 0.0, ni=d.get("recip_noinc", 0.0),
                 ext=d.get("recip_ext", 1.0) if d.get("recip", 0.0) > 0 else 0.0,
                 H=H, gdp=[x["gdp"] for x in s], gp=[x["inc"]["gini"] for x in s],
                 decl=mean("declared"), wdep=mean("wdep"), ell=mean("ell"),
                 lost=sum(x.get("rc_lost", 0) for x in yrs) / casc if casc > 0 else 0.0,
                 leak=sum(x.get("leak", 0) for x in yrs) / casc if casc > 0 else 0.0,
                 k_lo=sum(x["kinc"][lo] for x in yrs) if lo is not None else np.nan,
                 k_hi=sum(x["kinc"][hi] for x in yrs) if hi is not None else np.nan,
                 lo_name=kinds[lo] if lo is not None else "", hi_name=kinds[hi] if hi is not None else "")
        L = s[-1]
        for k in ["astar", "f_ad", "f_bz", "fm_ad", "fm_bz"]:
            r[k] = L.get(k, np.nan)
        r["cp_ad"] = L["cp_ad"] / max(L["n_ad_s"], 1) if "cp_ad" in L else np.nan
        r["cp_bz"] = L["cp_bz"] / max(L["n_bz_s"], 1) if "cp_bz" in L else np.nan
        r["g_pen"] = (L.get("g_pen") or {}).get("gini", np.nan) if isinstance(L.get("g_pen"), dict) else np.nan
        r["g_npen"] = (L.get("g_npen") or {}).get("gini", np.nan) if isinstance(L.get("g_npen"), dict) else np.nan
        rows.append(r)
    return pd.DataFrame(rows)


df = pd.concat([load(Path(p)) for p in sys.argv[1:]], ignore_index=True)
KEYS = ["var", "sal", "rc", "ref", "fm", "rs", "rh", "ni", "ext"]
out = []
for g, dg in df.groupby("grid"):
    base = {r.seed: r for r in dg[dg.regime == "none"].itertuples()}
    off = {(r.var, r.sal, r.seed): r for r in dg[(dg.rc == 0) & dg.regime.str.startswith("dl")].itertuples()}
    if not off:  # grids de sensibilidad: la DL sin regla está en crec_v4_recip
        off = {(r.var, r.sal, r.seed): r for r in df[(df.grid == "crec_v4_recip") & (df.rc == 0) & df.regime.str.startswith("dl")].itertuples()}
    for r in dg[dg.regime != "none"].itertuples():
        if r.seed not in base:  # corrida parcial sin su base
            continue
        b = base[r.seed]
        H = r.H
        o = {k: getattr(r, k) for k in ["grid", "seed"] + KEYS}
        o["d_gdp"] = 100 * (sum(r.gdp[1:H + 1]) / sum(b.gdp[1:H + 1]) - 1)
        o["d_gini"] = r.gp[H] - b.gp[H]
        o["lvl"] = 100 * (r.gdp[H] / b.gdp[H] - 1)
        o["inc_lo"] = 100 * (r.k_lo / b.k_lo - 1)
        o["inc_hi"] = 100 * (r.k_hi / b.k_hi - 1)
        z = off.get((r.var, r.sal, r.seed))
        if r.rc > 0 and z is not None:
            o["rr_gdp"] = 100 * (sum(r.gdp[1:H + 1]) / sum(z.gdp[1:H + 1]) - 1)
            o["rr_gini"] = r.gp[H] - z.gp[H]
            o["rr_decl"] = r.decl - z.decl
            o["rr_wdep"] = r.wdep - z.wdep
            o["rr_lo"] = 100 * (r.k_lo / z.k_lo - 1)
            o["rr_hi"] = 100 * (r.k_hi / z.k_hi - 1)
        for k in ["decl", "wdep", "ell", "lost", "leak", "astar", "f_ad", "f_bz", "fm_ad", "fm_bz", "cp_ad", "cp_bz", "g_pen", "g_npen"]:
            o[k] = getattr(r, k)
        out.append(o)
j = pd.DataFrame(out)
num = [c for c in j.columns if c not in ["grid", "seed"] + KEYS]
agg = j.groupby(["grid"] + KEYS, dropna=False)[num].mean()
agg["n"] = j.groupby(["grid"] + KEYS, dropna=False).size()
agg["d_gdp_sd"] = j.groupby(["grid"] + KEYS, dropna=False)["d_gdp"].std()
agg["cost"] = agg["d_gdp"] / (100 * agg["d_gini"])
if "rr_gdp" in agg:
    agg["rr_cost"] = agg["rr_gdp"] / (100 * agg["rr_gini"])
agg = agg.reset_index()
outdir = Path(sys.argv[1])
agg.to_csv(outdir / "resumen_v4.csv", index=False)
pd.set_option("display.width", 320); pd.set_option("display.max_rows", 500); pd.set_option("display.max_columns", 60)
print(f"rubro de menor margen: {df.lo_name.iloc[0]}; de mayor margen: {df.hi_name.iloc[0]}")
A = ["grid", "var", "sal", "rc", "ref", "fm", "rs", "rh", "ni", "ext", "n", "d_gdp", "d_gdp_sd", "d_gini", "cost", "lvl"]
B = ["grid", "var", "sal", "rc", "ref", "fm", "rs", "rh", "ni", "ext", "rr_gdp", "rr_gini", "rr_cost", "rr_decl", "rr_wdep", "rr_lo", "rr_hi", "inc_lo", "inc_hi"]
C = ["grid", "var", "sal", "rc", "ref", "fm", "rs", "rh", "ni", "ext", "decl", "wdep", "ell", "astar", "f_ad", "f_bz", "fm_ad", "fm_bz", "cp_ad", "cp_bz", "lost", "leak", "g_pen", "g_npen"]
for cols in (A, B, C):
    print(agg[[c for c in cols if c in agg]].round(4).to_string(index=False))
    print()

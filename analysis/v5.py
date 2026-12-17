"""Resumen de los grids v5 (reciprocidad orientada a la utilidad declarada, DESIGN §10-Q29, ESTUDIO_CRECIMIENTO §9f):
crec_v5_recip (sin salida de DL) y crec_v5_recip_exit (growth.dl_exit 0,5).
Variante v5 = "alcance:unidad:a*fijo:k:mensual" (ver crecimiento.rs, «Versión 5»).
Base: `none` con la misma semilla y grid. H = último año (20):
  d_gdp = PIB acumulado años 1..H vs base (%); d_gini = Gini año H − base; cost = d_gdp/(100·d_gini).
Contra la misma DL sin regla (mismo grid, θ y semilla): rr_gdp, rr_gini, rr_cost como en v4.py, y
  rr_decl = Δ(utilidad declarada / distribuible de los comercios en DL), media años 1..H, en puntos (×100);
  rr_decl_in = Δ(declarado que entra a DL / distribuible de todos los comercios), en puntos (cuenta la salida);
  rr_dH = ídem rr_decl en el año H; rr_q1..rr_q5 = ingreso per cápita del año H por quintil del año 0 (%).
Regla: stick = Σ s_b·pot_b / distribuible (lo que los comercios reciben como dueñas, y conservan, por peso de
  utilidad distribuible; solo se registra con la regla o con salida de DL); stick_o = ídem de los dueños (s_o·pot_o); bonus = premio mensual medio por peso declarado;
  t_bz / ab_bz = meta y ā medios de los comercios; f_bz = fracción de comercios con f < 1, fm_bz = f medio;
  fm_own = f medio de los dueños; cp_bz = fracción de comercios adheridos; exit = comercios que salieron de DL / total.
Reasignado (años 1..H): lost = reasignado sumado sobre todos los saltos / utilidad que entra a la cascada (puede pasar de 1); rd_<grupo> = neto recibido por el grupo / total perdido (%),
  grupos q1..q5 (personas con ingreso propio por quintil del hogar), noinc, firm, gov (con empresas públicas), ext.
Uso: python analysis/v5.py runs/crec_v5_recip runs/crec_v5_recip_exit
"""
import json, sys
from pathlib import Path
import numpy as np
import pandas as pd

GR = ["q1", "q2", "q3", "q4", "q5", "noinc", "firm", "gov", "ext"]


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
        yrs = s[1:H + 1]
        mean = lambda key: float(np.mean([x.get(key, np.nan) for x in yrs]))
        casc = sum(x.get("cascade", 0) for x in yrs)
        rc = d.get("recip", 0.0)
        r = dict(grid=run.name, regime=d["regime"], var=variant(d["regime"]), seed=d["seed"],
                 sal=d["salience"] if d["regime"].startswith("dl") else 1.0, rc=rc,
                 v5=d.get("recip_v5", "") if rc > 0 else "off", ex=d.get("dl_exit", 0.0),
                 H=H, gdp=[x["gdp"] for x in s], gp=[x["inc"]["gini"] for x in s],
                 decl=mean("declared"), decl_dl=mean("decl_dl"), decl_in=mean("decl_in"), dH=s[-1].get("decl_dl", np.nan),
                 stick=mean("stick"), stick_o=mean("stick_o"), ell=mean("ell"),
                 exit=s[-1].get("exited", 0) / d["businesses"],
                 lost=sum(x.get("rc_lost", 0) for x in yrs) / casc if casc > 0 else 0.0,
                 pc0=np.array(d["hh"]["pc0"], float), pc=np.array(d["hh"]["pc"], float))
        if rc == 0 and r["ex"] == 0:  # sin regla ni salida el modelo no sigue la cascada propia
            r["stick"] = r["stick_o"] = np.nan
        L = s[-1]
        for k in ["t_bz", "ab_bz", "f_bz", "fm_bz", "fm_own"]:
            r[k] = L.get(k, np.nan)
        r["bonus"] = mean("bonus") if rc > 0 else np.nan
        r["cp_bz"] = L["cp_bz"] / max(L["n_bz_s"], 1) if "cp_bz" in L else np.nan
        if rc > 0:
            g = np.sum([x["rd_g"] for x in yrs], axis=0)
            l = np.sum([x["rd_l"] for x in yrs], axis=0)
            tot = l.sum()
            for i, k in enumerate(GR):
                r["rd_" + k] = 100 * (g[i] - l[i]) / tot if tot > 0 else np.nan
        rows.append(r)
    return pd.DataFrame(rows)


def quint(pc0, pc, pcz):
    """Ingreso per cápita del año H por quintil del año 0: corrida vs referencia (%)."""
    o = np.argsort(pc0, kind="stable")
    n = len(o)
    return [100 * (pc[o[q * n // 5:(q + 1) * n // 5]].mean() / pcz[o[q * n // 5:(q + 1) * n // 5]].mean() - 1) for q in range(5)]


df = pd.concat([load(Path(p)) for p in sys.argv[1:]], ignore_index=True)
KEYS = ["var", "sal", "v5", "ex"]
out = []
for gname, dg in df.groupby("grid"):
    base = {r.seed: r for r in dg[dg.regime == "none"].itertuples()}
    off = {(r.var, r.sal, r.seed): r for r in dg[(dg.rc == 0) & dg.regime.str.startswith("dl")].itertuples()}
    for r in dg[dg.regime != "none"].itertuples():
        if r.seed not in base:
            continue
        b = base[r.seed]
        H = r.H
        o = {k: getattr(r, k) for k in ["grid", "seed"] + KEYS}
        o["d_gdp"] = 100 * (sum(r.gdp[1:H + 1]) / sum(b.gdp[1:H + 1]) - 1)
        o["d_gini"] = r.gp[H] - b.gp[H]
        z = off.get((r.var, r.sal, r.seed))
        if r.rc > 0 and z is not None:
            o["rr_gdp"] = 100 * (sum(r.gdp[1:H + 1]) / sum(z.gdp[1:H + 1]) - 1)
            o["rr_gini"] = r.gp[H] - z.gp[H]
            o["rr_decl"] = 100 * (r.decl_dl - z.decl_dl)
            o["rr_decl_in"] = 100 * (r.decl_in - z.decl_in)
            o["rr_dH"] = 100 * (r.dH - z.dH)
            o["rr_exit"] = 100 * (r.exit - z.exit)
            for q, v in enumerate(quint(r.pc0, r.pc, z.pc)):
                o[f"rr_q{q + 1}"] = v
        for k in ["decl", "decl_dl", "decl_in", "exit", "stick", "stick_o", "bonus", "t_bz", "ab_bz", "f_bz", "fm_bz", "fm_own", "cp_bz", "lost", "ell"] + ["rd_" + g for g in GR]:
            o[k] = getattr(r, k, np.nan)
        out.append(o)
j = pd.DataFrame(out)
num = [c for c in j.columns if c not in ["grid", "seed"] + KEYS]
gb = j.groupby(["grid"] + KEYS, dropna=False)
agg = gb[num].mean()
agg["n"] = gb.size()
agg["d_gdp_sd"] = gb["d_gdp"].std()
if "rr_decl" in agg:
    agg["rr_decl_sd"] = gb["rr_decl"].std()
agg["cost"] = agg["d_gdp"] / (100 * agg["d_gini"])
if "rr_gdp" in agg:
    agg["rr_cost"] = agg["rr_gdp"] / (100 * agg["rr_gini"])
agg = agg.reset_index()
agg.to_csv(Path(sys.argv[1]) / "resumen_v5.csv", index=False)
pd.set_option("display.width", 320); pd.set_option("display.max_rows", 500); pd.set_option("display.max_columns", 60)
K = ["grid", "var", "sal", "v5"]
A = K + ["n", "d_gdp", "d_gdp_sd", "d_gini", "cost", "rr_gdp", "rr_gini", "rr_cost"]
B = K + ["decl_dl", "rr_decl", "rr_decl_sd", "rr_dH", "rr_decl_in", "exit", "rr_exit", "stick", "stick_o", "bonus", "t_bz", "ab_bz", "f_bz", "fm_bz", "fm_own", "cp_bz"]
C = K + ["lost"] + ["rd_" + g for g in GR] + [f"rr_q{q}" for q in range(1, 6)]
for cols in (A, B, C):
    print(agg[[c for c in cols if c in agg]].round(4).to_string(index=False))
    print()

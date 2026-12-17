"""Resumen de los grids v6 (DESIGN §10-Q27 retención y Q30 anclaje a la base tributaria; ESTUDIO_CRECIMIENTO §9g):
crec_v6_ret (reserva fl × retorno normal r × er × θ, semillas 7 y 11), crec_v6_ret_exit (con salida de DL medida con la
cuña media), crec_v6_ret_eta (inversión con eta 1) y crec_v6_anc (declaración anclada, brecha g igual para DL y para
los impuestos).
Base: `none` con la misma semilla (de cualquiera de los directorios: sin redistribución la retención es 1 y er, eta y
θ no cambian nada). H = último año (20):
  d_gdp = PIB acumulado años 1..H vs base (%); d_gdpH = PIB del año H vs base (%); d_gini = Gini año H − base;
  cost = d_gdp/(100·d_gini) (% del PIB acumulado por punto de Gini; negativo = pierde PIB);
  keep = d_gini / d_gini de la DL piso sin reserva ni retorno normal (fl 0, r 0) con el mismo er, θ, eta y semilla;
  r_own = retención marginal del dueño (media años 1..H, ponderada por ventas); r_avg = retención media (v6);
  decl = utilidad declarada / distribuible (media años 1..H); exit = comercios que salieron de DL / total (año H).
Uso: python analysis/v6.py runs/crec_v6_ret runs/crec_v6_ret_exit runs/crec_v6_ret_eta runs/crec_v6_anc
"""
import json, sys
from pathlib import Path
import numpy as np
import pandas as pd


def parse(reg):
    p = reg.split(":")
    if p[0] == "dl":
        wd, fl = float(p[3]), float(p[4])
        ace = float(p[5]) if len(p) > 5 else 0.0
        return ("dl_wd" if wd > 0 else "dl_piso"), fl, (0.08 if ace >= 1 else ace)
    return reg, np.nan, np.nan


def load(run):
    rows = []
    for f in sorted(run.glob("*.json")):
        d = json.loads(f.read_text())
        s = d["series"]
        H = len(s) - 1
        yrs = s[1:H + 1]
        mean = lambda key: float(np.mean([x.get(key, np.nan) for x in yrs]))
        var, fl, r = parse(d["regime"])
        dl = d["regime"].startswith("dl")
        rows.append(dict(grid=run.name, regime=d["regime"], var=var, fl=fl, r=r, seed=d["seed"],
                         er=d["eps_real"], eta=d["eta"], sal=d["salience"] if dl else d.get("sal_tax", 1.0),
                         ex=d.get("dl_exit", 0.0), anc=d.get("anchor", 0.0), gap=d.get("tax_gap", 0.0) if d.get("anchor", 0.0) > 0 else np.nan,
                         H=H, gdp=[x["gdp"] for x in s], gp=[x["inc"]["gini"] for x in s],
                         r_own=mean("r_owner"), r_avg=mean("r_avg"), decl=mean("declared"),
                         exit=s[-1].get("exited", 0) / d["businesses"]))
    return pd.DataFrame(rows)


df = pd.concat([load(Path(p)) for p in sys.argv[1:]], ignore_index=True)
base = {r.seed: r for r in df[df.regime == "none"].itertuples()}
out = []
for r in df[df.regime != "none"].itertuples():
    if r.seed not in base:
        continue
    b = base[r.seed]
    H = r.H
    o = {k: getattr(r, k) for k in ["grid", "regime", "var", "fl", "r", "seed", "er", "eta", "sal", "ex", "anc", "gap", "r_own", "r_avg", "decl", "exit"]}
    o["d_gdp"] = 100 * (sum(r.gdp[1:H + 1]) / sum(b.gdp[1:H + 1]) - 1)
    o["d_gdpH"] = 100 * (r.gdp[H] / b.gdp[H] - 1)
    o["d_gini"] = r.gp[H] - b.gp[H]
    out.append(o)
j = pd.DataFrame(out)
# keep: contra la DL piso fl 0, r 0 del mismo grid de inversión (eta), er, θ y semilla, sin salida ni anclaje.
ref = j[(j["var"] == "dl_piso") & (j.fl == 0) & (j.r == 0) & (j.ex == 0) & (j.anc == 0)]
refg = {(x.eta, x.er, x.sal, x.seed): x.d_gini for x in ref.itertuples()}
j["keep"] = [x.d_gini / refg.get((x.eta, x.er, x.sal, x.seed), np.nan) for x in j.itertuples()]

KEYS = ["grid", "var", "fl", "r", "er", "eta", "sal", "ex", "anc", "gap"]
NUM = ["d_gdp", "d_gdpH", "d_gini", "keep", "r_own", "r_avg", "decl", "exit"]
gb = j.groupby(KEYS, dropna=False)
agg = gb[NUM].mean()
agg["n"] = gb.size()
agg["d_gdp_sd"] = gb["d_gdp"].std()
agg["cost"] = agg["d_gdp"] / (100 * agg["d_gini"])
agg = agg.reset_index()
agg.to_csv(Path(sys.argv[1]) / "resumen_v6.csv", index=False)
j.to_csv(Path(sys.argv[1]) / "corridas_v6.csv", index=False)

pd.set_option("display.width", 320); pd.set_option("display.max_rows", 500); pd.set_option("display.max_columns", 60)
COLS = ["var", "fl", "r", "er", "eta", "sal", "n", "d_gdp", "d_gdp_sd", "d_gdpH", "d_gini", "cost", "keep", "r_own", "r_avg", "decl", "exit"]


def show(title, a, cols=COLS):
    print(f"== {title}")
    print(a[[c for c in cols if c in a]].round(4).to_string(index=False))
    print()


ret = agg[agg.grid == "crec_v6_ret"]
show("v6_ret (todas las semillas)", ret.sort_values(["er", "sal", "var", "fl", "r"]))
# Solo semilla 7, para que todas las celdas comparen lo mismo.
j7 = j[(j.grid == "crec_v6_ret") & (j.seed == 7)]
for er in sorted(j7.er.unique()):
    for sal in sorted(j7[j7["var"] == "dl_piso"].sal.unique()):
        x = j7[(j7["var"] == "dl_piso") & (j7.er == er) & (j7.sal == sal)]
        print(f"-- semilla 7, er {er}, θ {sal}: d_gdp (%) | d_gini | r_avg")
        print(pd.concat([x.pivot_table(index="fl", columns="r", values=v).add_prefix(v[:6] + "_r") for v in ["d_gdp", "d_gini", "r_avg"]], axis=1).round(4).to_string())
        t = j7[(j7["var"] != "dl_piso") & (j7.er == er)][["var", "d_gdp", "d_gini"]]
        print(t.round(4).to_string(index=False))
        print()
show("v6_ret_exit", agg[agg.grid == "crec_v6_ret_exit"].sort_values(["sal", "fl", "r"]))
show("v6_ret_eta", agg[agg.grid == "crec_v6_ret_eta"].sort_values(["var", "fl", "r"]))
anc = agg[agg.grid == "crec_v6_anc"].sort_values(["var", "fl", "sal", "gap"])
show("v6_anc", anc, ["var", "fl", "r", "sal", "gap", "n", "d_gdp", "d_gdp_sd", "d_gdpH", "d_gini", "cost", "r_own", "r_avg", "decl"])
# Las mismas configuraciones sin anclaje (er 0,2, semillas 7 y 11): DL piso desde v6_ret; impuestos desde v6_ret.
na = agg[(agg.grid == "crec_v6_ret") & (agg.er == 0.2) & (agg.eta == 0) & ((agg["var"] != "dl_piso") | (agg.r == 0.08))]
show("sin anclaje (v6_ret, er 0,2)", na.sort_values(["var", "fl", "sal"]), ["var", "fl", "r", "sal", "n", "d_gdp", "d_gdp_sd", "d_gini", "cost", "r_own", "r_avg", "decl"])

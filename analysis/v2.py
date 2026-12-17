"""Resumen de los grids v2.0 (crec_v2_agentes, crec_v2_invis, crec_v2_circ).
Los parámetros salen del nombre del archivo. Base: `none` con la misma semilla y el mismo auto/cut/dom (para agentes);
base0: `none` sin agentes. d_gdp = PIB acumulado años 1-20 vs base (%); d_gini = Gini final − base; d_gini_avg = media de
la diferencia en los 20 años; cost = d_gdp/(100·d_gini) y cost_avg igual con d_gini_avg (positivo = cuesta PIB);
net0 = Gini final − Gini de `none` sin agentes. ls = sueldos/PIB año 20; prov = utilidad de proveedores de agentes/PIB.
Uso: python analysis/v2.py runs/crec_v2_agentes
"""
import json, re, sys
from pathlib import Path
import pandas as pd

run = Path(sys.argv[1])
KEYS = ["sal", "sals", "ramp", "auto", "cut", "dom", "pref", "leak", "rep", "circ", "buy"]
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text()); s = d["series"]
    g = lambda k: float(m.group(1)) if (m := re.search(rf"_{k}([0-9.]+)_", f.name)) else 0.0
    r = dict(regime=d["regime"], er=d["eps_real"], seed=d["seed"], **{k: g(k) for k in KEYS})
    if r["sal"] == 0.0: r["sal"] = 1.0
    r.update(gdp_cum=sum(x["gdp"] for x in s[1:]), gini=s[-1]["inc"]["gini"], gpath=[x["inc"]["gini"] for x in s[1:]],
             ls=s[-1]["wages"] / s[-1]["gdp"], prov=s[-1].get("prov", 0) / s[-1]["gdp"], r_own=s[-1]["r_owner"])
    rows.append(r)
df = pd.DataFrame(rows)
nb = df[df.regime == "none"]
key = lambda r: (r.seed, r.auto, r.cut, r.dom)
base = {key(r): r for r in nb.itertuples()}
base0 = {r.seed: r for r in nb[nb.auto == 0].itertuples()}
j = df[df.regime != "none"].copy()
B = [base.get(key(r)) or base[(r.seed, r.auto, r.cut, 0.0)] for r in j.itertuples()]
j["d_gdp"] = [100 * (r.gdp_cum / b.gdp_cum - 1) for r, b in zip(j.itertuples(), B)]
j["d_gini"] = [r.gini - b.gini for r, b in zip(j.itertuples(), B)]
j["d_gini_avg"] = [sum(x - y for x, y in zip(r.gpath, b.gpath)) / len(r.gpath) for r, b in zip(j.itertuples(), B)]
j["net0"] = [r.gini - base0[r.seed].gini for r in j.itertuples()]
cols = ["regime", "er"] + [k for k in KEYS if df[k].nunique() > 1]
agg = j.groupby(cols).agg(n=("seed", "size"), d_gdp=("d_gdp", "mean"), d_gdp_sd=("d_gdp", "std"), d_gini=("d_gini", "mean"),
                          d_gini_avg=("d_gini_avg", "mean"), net0=("net0", "mean"), ls=("ls", "mean"), prov=("prov", "mean"),
                          r20=("r_own", "mean")).reset_index()
agg["cost"] = -agg.d_gdp / (-100 * agg.d_gini)
agg["cost_avg"] = -agg.d_gdp / (-100 * agg.d_gini_avg)
agg.to_csv(run / "resumen.csv", index=False)
pd.set_option("display.width", 260); pd.set_option("display.max_rows", 500)
print(agg.round(3).to_string(index=False))

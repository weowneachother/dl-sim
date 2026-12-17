"""Resumen de runs/crec_gradual: cada variante contra `none` (misma semilla).
ramp/adapt salen del nombre del archivo. d_gdp = PIB acumulado años 1-20 vs none (%); d_gini = Gini final − none;
d_gini_avg = media de la diferencia de Gini en los 20 años; cost = d_gdp / (−100·d_gini); cost_avg usa d_gini_avg.
Uso: python analysis/gradual.py runs/crec_gradual
"""
import json, re, sys
from pathlib import Path
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/crec_gradual")
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text()); s = d["series"]
    g = lambda k: float(m.group(1)) if (m := re.search(rf"_{k}([0-9.]+)_", f.name)) else 0.0
    rows.append(dict(regime=d["regime"], er=d["eps_real"], sal=d["salience"] if d["regime"].startswith("dl") else d["sal_tax"],
                     half=d["sal_half"], ramp=g("ramp"), adapt=g("adapt"), jnd=g("jnd"), seed=d["seed"],
                     gdp_cum=sum(r["gdp"] for r in s[1:]), gini=s[-1]["inc"]["gini"],
                     gpath=[r["inc"]["gini"] for r in s[1:]], r_own=s[-1]["r_owner"], r_own5=s[min(5, len(s)-1)]["r_owner"]))
df = pd.DataFrame(rows)
base = df[df.regime == "none"].set_index("seed")  # none no depende de ε_real
j = df[df.regime != "none"].copy()
j["d_gdp"] = [100 * (r.gdp_cum / base.loc[r.seed, "gdp_cum"] - 1) for r in j.itertuples()]
j["d_gini"] = [r.gini - base.loc[r.seed, "gini"] for r in j.itertuples()]
j["d_gini_avg"] = [sum(a - b for a, b in zip(r.gpath, base.loc[r.seed, "gpath"])) / len(r.gpath) for r in j.itertuples()]
agg = j.groupby(["regime", "er", "sal", "half", "adapt", "jnd", "ramp"]).agg(
    n=("seed", "size"), d_gdp=("d_gdp", "mean"), d_gini=("d_gini", "mean"), d_gini_avg=("d_gini_avg", "mean"),
    r5=("r_own5", "mean"), r20=("r_own", "mean")).reset_index()
agg["cost"] = agg.d_gdp / (-100 * agg.d_gini)
agg["cost_avg"] = agg.d_gdp / (-100 * agg.d_gini_avg)  # por punto de Gini medio en los 20 años
agg.drop(columns=[]).to_csv(run / "resumen.csv", index=False)
pd.set_option("display.width", 250); pd.set_option("display.max_rows", 500)
print(agg.round(3).to_string(index=False))

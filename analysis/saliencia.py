"""Summary of runs/crec_saliencia: each variant against `none` (same seed and mpi; none does not depend on ε_real).

Usage: python analysis/saliencia.py runs/crec_saliencia  -> <run>/resumen.csv + stdout
"""
import json, sys
from pathlib import Path
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/crec_saliencia")
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text()); s = d["series"]; last = s[-1]
    rows.append(dict(regime=d["regime"], er=d["eps_real"], sal=d["salience"], salt=d["sal_tax"], half=d["sal_half"],
                     earned=d["earned"], mpi=d["mpi"], sal_shift=d.get("sal_shift", 0), sal_wage=d.get("sal_wage", 0), seed=d["seed"], gdp_cum=sum(r["gdp"] for r in s[1:]),
                     gini=last["inc"]["gini"], declared=last["declared"], ell=last["ell"], k=last["k"]))
df = pd.DataFrame(rows)
base = df[df.regime == "none"].groupby(["mpi", "seed"])[["gdp_cum", "gini"]].mean()
j = df.join(base, on=["mpi", "seed"], rsuffix="_0")
j["d_gdp"] = 100 * (j.gdp_cum / j.gdp_cum_0 - 1)
j["d_gini"] = j.gini - j.gini_0
j = j[j.regime != "none"]
j.to_csv(run / "resumen.csv", index=False)
agg = j.groupby(["regime", "er", "sal", "salt", "half", "earned", "mpi", "sal_shift", "sal_wage"]).agg(
    n=("seed", "size"), d_gdp=("d_gdp", "mean"), d_gini=("d_gini", "mean"), decl=("declared", "mean")).reset_index()
agg["gdp_per_gini"] = agg.d_gdp / (-100 * agg.d_gini)  # % of GDP per Gini point
pd.set_option("display.width", 250); pd.set_option("display.max_rows", 500)
print(agg.round(3).to_string(index=False))

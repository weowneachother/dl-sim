"""Summary of runs/crec_agentico: job displacement by agents (auto, agent_cut) under each regime.
Base 1: `none` with the same auto/cut and the same seed (how much does the regime correct?).
Base 0: `none` without agents, same seed (how much of the agentic shock does it undo?).
ls = wage share in year 20 (wages/gdp); gini = final income Gini; d_gdp = cumulative GDP years 1-20 vs base (%).
cost = d_gdp / (−100·d_gini) against base 1. undo = fraction of the agent-driven rise in Gini that the regime reverses.
Usage: python analysis/agentico.py runs/crec_agentico
"""
import json, re, sys
from pathlib import Path
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/crec_agentico")
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text()); s = d["series"]
    g = lambda k: float(m.group(1)) if (m := re.search(rf"_{k}([0-9.]+)_", f.name)) else 0.0
    rows.append(dict(regime=d["regime"], er=d["eps_real"], auto=g("auto"), cut=g("cut"), seed=d["seed"],
                     gdp_cum=sum(r["gdp"] for r in s[1:]), gini=s[-1]["inc"]["gini"], ls=s[-1]["wages"] / s[-1]["gdp"],
                     agent=s[-1]["agent"] / s[-1]["gdp"]))
df = pd.DataFrame(rows)
nb = df[df.regime == "none"].set_index(["auto", "cut", "seed"])  # none does not depend on ε_real
j = df[df.regime != "none"].copy()
b1 = [nb.loc[(r.auto, r.cut, r.seed)] for r in j.itertuples()]
b0 = [nb.loc[(0.0, 0.0, r.seed)] for r in j.itertuples()]
j["d_gdp"] = [100 * (r.gdp_cum / b.gdp_cum - 1) for r, b in zip(j.itertuples(), b1)]
j["d_gini"] = [r.gini - b.gini for r, b in zip(j.itertuples(), b1)]
j["d_gini0"] = [r.gini - b.gini for r, b in zip(j.itertuples(), b0)]
j["shock"] = [a.gini - b.gini for a, b in zip(b1, b0)]
agg = j.groupby(["regime", "er", "auto", "cut"]).agg(n=("seed", "size"), ls=("ls", "mean"), agent=("agent", "mean"),
    gini=("gini", "mean"), shock=("shock", "mean"), d_gini=("d_gini", "mean"), d_gini0=("d_gini0", "mean"),
    d_gdp=("d_gdp", "mean")).reset_index()
agg["cost"] = agg.d_gdp / (-100 * agg.d_gini)
nn = df[df.regime == "none"].groupby(["auto", "cut"]).agg(ls=("ls", "mean"), agent=("agent", "mean"), gini=("gini", "mean"),
    gdp_cum=("gdp_cum", "mean")).reset_index()
agg.to_csv(run / "resumen.csv", index=False); nn.to_csv(run / "none.csv", index=False)
pd.set_option("display.width", 250); pd.set_option("display.max_rows", 500)
print(nn.round(3).to_string(index=False)); print(agg.round(3).to_string(index=False))

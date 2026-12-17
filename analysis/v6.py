"""Summary of the v6 sweeps (DESIGN §10-Q27 retention and Q30 anchoring to the tax base; ESTUDIO_CRECIMIENTO §9g):
crec_v6_ret (reserve fl × normal return r × er × θ, seeds 7 and 11), crec_v6_ret_exit (with exit from DL measured with the
average wedge), crec_v6_ret_eta (investment with eta 1) and crec_v6_anc (anchored declaration, same gap g for DL and for
the taxes).
Base: `none` with the same seed (from any of the directories: without redistribution the retention is 1 and er, eta and
θ change nothing). H = last year (20):
  d_gdp = cumulative GDP years 1..H vs base (%); d_gdpH = GDP in year H vs base (%); d_gini = Gini in year H − base;
  cost = d_gdp/(100·d_gini) (% of cumulative GDP per Gini point; positive = loses GDP for each point of Gini reduced);
  keep = d_gini / d_gini of floor DL without reserve or normal return (fl 0, r 0) with the same er, θ, eta and seed;
  r_own = the owner's marginal retention (mean of years 1..H, weighted by sales); r_avg = average retention (v6);
  decl = declared profit / distributable (mean of years 1..H); exit = firms that left DL / total (year H).
Usage: python analysis/v6.py runs/crec_v6_ret runs/crec_v6_ret_exit runs/crec_v6_ret_eta runs/crec_v6_anc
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
# keep: against floor DL fl 0, r 0 of the same investment sweep (eta), er, θ and seed, without exit or anchoring.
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
show("v6_ret (all seeds)", ret.sort_values(["er", "sal", "var", "fl", "r"]))
# Seed 7 only, so that every cell compares the same thing.
j7 = j[(j.grid == "crec_v6_ret") & (j.seed == 7)]
for er in sorted(j7.er.unique()):
    for sal in sorted(j7[j7["var"] == "dl_piso"].sal.unique()):
        x = j7[(j7["var"] == "dl_piso") & (j7.er == er) & (j7.sal == sal)]
        print(f"-- seed 7, er {er}, θ {sal}: d_gdp (%) | d_gini | r_avg")
        print(pd.concat([x.pivot_table(index="fl", columns="r", values=v).add_prefix(v[:6] + "_r") for v in ["d_gdp", "d_gini", "r_avg"]], axis=1).round(4).to_string())
        t = j7[(j7["var"] != "dl_piso") & (j7.er == er)][["var", "d_gdp", "d_gini"]]
        print(t.round(4).to_string(index=False))
        print()
show("v6_ret_exit", agg[agg.grid == "crec_v6_ret_exit"].sort_values(["sal", "fl", "r"]))
show("v6_ret_eta", agg[agg.grid == "crec_v6_ret_eta"].sort_values(["var", "fl", "r"]))
anc = agg[agg.grid == "crec_v6_anc"].sort_values(["var", "fl", "sal", "gap"])
show("v6_anc", anc, ["var", "fl", "r", "sal", "gap", "n", "d_gdp", "d_gdp_sd", "d_gdpH", "d_gini", "cost", "r_own", "r_avg", "decl"])
# The same configurations without anchoring (er 0.2, seeds 7 and 11): floor DL from v6_ret; taxes from v6_ret.
na = agg[(agg.grid == "crec_v6_ret") & (agg.er == 0.2) & (agg.eta == 0) & ((agg["var"] != "dl_piso") | (agg.r == 0.08))]
show("without anchoring (v6_ret, er 0.2)", na.sort_values(["var", "fl", "sal"]), ["var", "fl", "r", "sal", "n", "d_gdp", "d_gdp_sd", "d_gini", "cost", "r_own", "r_avg", "decl"])

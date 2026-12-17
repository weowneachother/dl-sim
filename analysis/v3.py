"""Summary of the v3 sweeps (crec_v3_circ: persistent partial circle; crec_v3_hk: human capital channel).
Base: `none` with the same seed. For each horizon H (20 and, if present, 40 years):
  d_gdp{H}  = cumulative GDP years 1..H vs base (%);   d_gini{H} = Gini in year H − base;
  cost{H}   = d_gdp/(100·d_gini) (positive = costs GDP per Gini point);  lvl{H} = GDP in year H vs base (%).
Circle (crec_v3_circ): hin = households with at least one adult who is an employee or owner of a circle firm at the start.
  dg_in/dg_out = Gini in year 20 inside/outside − Gini of the same households in `none`; dm_in/dm_out = mean pc income (%);
  va0 = VA of the circle's original firms / GDP (year 20); va_now = VA of those still inside / GDP;
  exited = firms that left (cumul.); moved = employees who switched to outside; emp_in = employees inside in year 20.
Human capital: hk = income from matured schooling / GDP (year H); hk_sp = cumulative schooling spending / cumul. GDP.
Writes resumen.csv and, if there is a sectoral tax (div with circ_frac>0), equiv.csv: GDP of the sectoral div interpolated
linearly (τ 0.3/0.6/0.9) at the ΔGini of each DL variant with the same circle fraction and the same exit rule.
Usage: python analysis/v3.py runs/crec_v3_circ
"""
import json, sys
from pathlib import Path
import numpy as np
import pandas as pd


def gini(x):
    x = np.sort(np.asarray(x, float))
    n = len(x)
    return float((2 * np.arange(1, n + 1) - n - 1) @ x / (n * x.sum())) if n and x.sum() > 0 else float("nan")


run = Path(sys.argv[1])
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text())
    s = d["series"]
    r = dict(regime=d["regime"], seed=d["seed"], sal=d["salience"], leak=float(f.name.split("_leak")[1].split("_")[0]) if "_leak" in f.name else 0.0,
             cf=d["circ_frac"], cc=d["circ_cons"], cx=d["circ_exit"], buy=d["buy_pref"], hk=d["hk"], hkb=d["hk_base"],
             years=len(s) - 1, gdp=[x["gdp"] for x in s], gp=[x["inc"]["gini"] for x in s], hkv=[x.get("hk", 0) for x in s],
             hks=[x.get("hk_spend", 0) for x in s], pc=d["hh"]["pc"], hin=d["hin"], last=s[-1], r_own=s[-1]["r_owner"])
    if r["regime"].startswith("div") or r["regime"].startswith("prog"):
        r["sal"] = 1.0
    rows.append(r)
df = pd.DataFrame(rows)
base = {r.seed: r for r in df[df.regime == "none"].itertuples()}
Y = int(df.years.max())
HS = sorted({min(20, Y), Y})
out = []
for r in df[df.regime != "none"].itertuples():
    b = base[r.seed]
    o = dict(regime=r.regime, seed=r.seed, sal=r.sal, leak=r.leak, cf=r.cf, cc=r.cc, cx=r.cx, buy=r.buy, hk=r.hk, hkb=r.hkb)
    for H in HS:
        o[f"d_gdp{H}"] = 100 * (sum(r.gdp[1:H + 1]) / sum(b.gdp[1:H + 1]) - 1)
        o[f"d_gini{H}"] = r.gp[H] - b.gp[H]
        o[f"lvl{H}"] = 100 * (r.gdp[H] / b.gdp[H] - 1)
        o[f"hk{H}"] = r.hkv[H] / r.gdp[H]
        o[f"hk_sp{H}"] = sum(r.hks[1:H + 1]) / sum(r.gdp[1:H + 1])
    if r.cf > 0:
        L = r.last
        hin = np.array(r.hin, bool)
        pc, pb = np.array(r.pc), np.array(b.pc)
        o.update(dg_in=gini(pc[hin]) - gini(pb[hin]), dg_out=gini(pc[~hin]) - gini(pb[~hin]),
                 dm_in=100 * (pc[hin].mean() / pb[hin].mean() - 1), dm_out=100 * (pc[~hin].mean() / pb[~hin].mean() - 1),
                 n_in=int(hin.sum()), va0=L["va_in0"] / L["gdp"], va_now=L["va_in"] / L["gdp"], exited=L["exited"],
                 moved=L["moved_w"], emp_in=L["emp_in"], firms_in=L["firms_in"])
    o["r_own"] = r.r_own
    out.append(o)
j = pd.DataFrame(out)
KEYS = [k for k in ["sal", "leak", "cf", "cc", "cx", "buy", "hk", "hkb"] if j[k].nunique() > 1]
cols = ["regime"] + KEYS
num = [c for c in j.columns if c not in cols + ["seed"]]
agg = j.groupby(cols)[num].mean()
agg["n"] = j.groupby(cols).size()
for H in HS:
    agg[f"d_gdp{H}_sd"] = j.groupby(cols)[f"d_gdp{H}"].std()
    agg[f"cost{H}"] = agg[f"d_gdp{H}"] / (100 * agg[f"d_gini{H}"])
agg = agg.reset_index()
agg.to_csv(run / "resumen.csv", index=False)
pd.set_option("display.width", 300); pd.set_option("display.max_rows", 500); pd.set_option("display.max_columns", 60)
show = cols + ["n"] + [c for H in HS for c in (f"d_gdp{H}", f"d_gdp{H}_sd", f"d_gini{H}", f"cost{H}", f"lvl{H}")]
if "va0" in agg:
    show += ["dg_in", "dg_out", "dm_in", "dm_out", "va0", "va_now", "exited", "moved", "emp_in"]
if j.hk.max() > 0:
    show += [f"hk{Y}", f"hk_sp{Y}"]
print(agg[[c for c in show if c in agg]].round(4).to_string(index=False))

# Sectoral tax with the same effect on Gini as DL (same circle fraction and same exit rule).
tax = agg[agg.regime.str.startswith("div") & (agg.cf > 0)] if "cf" in agg else agg.iloc[0:0]
G, D = f"d_gini{HS[0]}", f"d_gdp{HS[0]}"
if len(tax):
    eq = []
    for r in agg[agg.regime.str.startswith("dl") & (agg.cf > 0)].itertuples():
        t = tax[(tax.cf == r.cf) & (tax.cx == r.cx)].sort_values(G)
        g = getattr(r, G)
        if len(t) >= 2 and t[G].min() <= g <= t[G].max():
            tg = float(np.interp(g, t[G], t[D]))
        else:
            tg = float("nan")  # outside the range of τ: no extrapolation
        e = {k: getattr(r, k) for k in cols}
        e.update(d_gini=g, d_gdp_dl=getattr(r, D), d_gdp_tax=tg, ventaja_dl=getattr(r, D) - tg)
        eq.append(e)
    eq = pd.DataFrame(eq)
    eq.to_csv(run / "equiv.csv", index=False)
    print("\nSectoral div interpolated to the same ΔGini (ventaja_dl > 0: DL loses less GDP):")
    print(eq.round(4).to_string(index=False))

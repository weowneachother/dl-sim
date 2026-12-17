"""Resumen de runs/<name>/ de crecimiento.rs: cada variante contra `none` con la misma semilla y cierre.

Uso: python analysis/crecimiento.py runs/crec_grid
Escribe <run>/resumen.csv, <run>/frontera.png y una tabla por stdout. Si las corridas traen ingreso por hogar
(`hh`), también <run>/ganadores.csv: fracción de hogares que gana contra `none` y pérdida de los dueños (H3/H4).
"""
import json
import sys
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/crec_grid")
rows = []
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text())
    ser = d["series"]
    if len(ser) < 2:
        continue
    last = ser[-1]
    rows.append({
        "regime": d["regime"], "eps": d["eps_shift"], "eta": d["eta"], "er": d.get("eps_real", 0.1),
        "closure": d["closure"], "seed": d["seed"], "cap": d.get("owner_cap", 0.0), "years": last["year"],
        "gdp0": ser[0]["gdp"], "gdp": last["gdp"], "gdp_cum": sum(r["gdp"] for r in ser[1:]),
        "k": last["k"], "cons": last["cons"], "ell": last["ell"], "r_owner": last["r_owner"],
        "declared": last["declared"], "moved": last["moved"], "gini": last["inc"]["gini"],
        "p10": last["inc"]["p10"], "p50": last["inc"]["p50"], "pov": last["inc"]["pov"],
    })
df = pd.DataFrame(rows)
base = df[df.regime == "none"].set_index(["closure", "seed"])
for c in ["gdp", "gdp_cum", "k", "cons", "gini", "p10", "p50"]:
    df[c + "_none"] = [base.loc[(r.closure, r.seed), c] if (r.closure, r.seed) in base.index else float("nan") for r in df.itertuples()]
df["d_gdp"] = df.gdp / df.gdp_none - 1
df["d_gdp_cum"] = df.gdp_cum / df.gdp_cum_none - 1
df["d_gini"] = df.gini - df.gini_none
df["d_p10"] = df.p10 / df.p10_none - 1
df.to_csv(run / "resumen.csv", index=False)

keys = ["regime", "eps", "eta", "er", "cap", "closure"]
agg = df.groupby(keys).agg(n=("seed", "size"), years=("years", "min"), d_gdp=("d_gdp", "mean"), d_gdp_cum=("d_gdp_cum", "mean"),
                           gini=("gini", "mean"), d_gini=("d_gini", "mean"), d_p10=("d_p10", "mean"), k=("k", "mean"),
                           ell=("ell", "mean"), r_owner=("r_owner", "mean"), declared=("declared", "mean")).reset_index()
pd.set_option("display.width", 200)
print(agg.round(3).to_string(index=False))

# Frontera: caída de Gini contra cambio de PIB acumulado, un panel por supuesto de comportamiento.
fam = lambda r: r.split(":")[0]
combos = agg[["eps", "eta", "er", "cap", "closure"]].drop_duplicates().sort_values(["closure", "cap", "er", "eta", "eps"])
n = len(combos)
cols = 4
fig, axes = plt.subplots((n + cols - 1) // cols, cols, figsize=(4 * cols, 3.4 * ((n + cols - 1) // cols)), squeeze=False)
colors = {"dl": "#2a6fdb", "div": "#d98c1f", "prog": "#c23b3b", "none": "#555"}
for ax, (_, c) in zip(axes.flat, combos.iterrows()):
    sub = agg[(agg.eps == c.eps) & (agg.eta == c.eta) & (agg.er == c.er) & (agg.cap == c.cap) & (agg.closure == c.closure)]
    for _, r in sub.iterrows():
        ax.scatter(-r.d_gini, 100 * r.d_gdp_cum, color=colors[fam(r.regime)], s=30)
        ax.annotate(r.regime.replace("dl:", "").replace(":", "/"), (-r.d_gini, 100 * r.d_gdp_cum), fontsize=6)
    ax.axhline(0, color="#999", lw=0.5)
    ax.set_title(f"ε_shift {c.eps:g} η {c.eta:g} ε_real {c.er:g} tope {c.cap:g} {c.closure}", fontsize=8)
    ax.set_xlabel("baja de Gini", fontsize=7)
    ax.set_ylabel("Δ PIB acumulado %", fontsize=7)
for ax in axes.flat[n:]:
    ax.axis("off")
fig.tight_layout()
fig.savefig(run / "frontera.png", dpi=130)

# H3/H4: ganadores y perdedores por hogar contra `none` con la misma semilla.
hh = {}
for f in sorted(run.glob("*.json")):
    d = json.loads(f.read_text())
    if "hh" in d:
        hh[f.stem] = d
nones = {d["seed"]: d for d in hh.values() if d["regime"] == "none"}
out = []
for stem, d in hh.items():
    base = nones.get(d["seed"])
    if d["regime"] == "none" or base is None:
        continue
    pc, pc_n, own = d["hh"]["pc"], base["hh"]["pc"], base["hh"]["own"]
    assert base["hh"]["pc0"] == d["hh"]["pc0"], f"población distinta: {stem}"
    gain = [a / b - 1 for a, b in zip(pc, pc_n)]
    owners = [i for i, o in enumerate(own) if o > 0]
    top = sorted(owners, key=lambda i: -own[i])[: max(1, len(owners) // 10)]
    q = sorted(range(len(pc_n)), key=lambda i: pc_n[i])
    n5 = len(q) // 5
    out.append({
        "regime": d["regime"], "eps": d["eps_shift"], "eta": d["eta"], "er": d["eps_real"], "cap": d.get("owner_cap", 0.0),
        "seed": d["seed"], "winners": sum(g > 0 for g in gain) / len(gain),
        "owners_win": sum(gain[i] > 0 for i in owners) / max(1, len(owners)),
        "owners_gain": sum(gain[i] for i in owners) / max(1, len(owners)),
        "top_owners_gain": sum(gain[i] for i in top) / len(top),
        "q1_gain": sum(gain[i] for i in q[:n5]) / n5, "q5_gain": sum(gain[i] for i in q[-n5:]) / n5,
    })
if out:
    w = pd.DataFrame(out)
    w.to_csv(run / "ganadores.csv", index=False)
    print()
    print(w.groupby(["regime", "eps", "eta", "er", "cap"]).mean(numeric_only=True).drop(columns="seed").round(3).to_string())

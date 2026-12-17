"""Gráficos de la fase 2 (S1–S3, S8) a partir de runs/<name>/*.csv."""
import re
import sys
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/difusion")
frames = []
for f in sorted(run.glob("n*_xmin*_dust*.csv")):
    n, x, du = re.match(r"n(\d+)_xmin([\d.]+)_dust(\d+)\.csv", f.name).groups()
    d = pd.read_csv(f)
    d["n"], d["x_min"], d["dust"] = int(n), float(x), int(du)
    d["ex_per_node"] = d.exchanges / d.n
    frames.append(d)
df = pd.concat(frames)

panels = [
    ("density", "densidad nnz/n²"),
    ("frac_lt_100", "fracción de entradas < 100 unidades"),
    ("self_p50", "autopropiedad mediana"),
    ("ns_per_entry", "ns por entrada tocada"),
]
fig, axes = plt.subplots(2, 2, figsize=(12, 8))
for ax, (col, title) in zip(axes.flat, panels):
    for (n, x, du), g in df.groupby(["n", "x_min", "dust"]):
        ax.plot(g.ex_per_node, g[col], ls="-" if n == df.n.min() else "--", label=f"n={n} x_min={x:g} θ={du}")
    ax.set_title(title)
    ax.set_xlabel("intercambios por cuenta")
axes[0, 0].legend(fontsize=7)
fig.tight_layout()
fig.savefig(run / "difusion.png", dpi=110)

last = df.sort_values("tick").groupby(["n", "x_min", "dust"]).tail(1)
cols = ["n", "x_min", "dust", "ex_per_node", "density", "entries_p99", "frac_lt_100", "frac_lt_10k",
        "self_p10", "self_p50", "self_p90", "ns_per_entry", "touched_mean"]
print(last[cols].to_string(index=False, float_format=lambda v: f"{v:.4g}"))

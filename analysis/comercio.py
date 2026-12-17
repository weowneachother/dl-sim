"""Escenario de comercio (Q19, Q20): autopropiedad de locales de alto tráfico y tamaño del estado."""
import re
import sys
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import pandas as pd

run = Path(sys.argv[1] if len(sys.argv) > 1 else "runs/comercio")
frames = []
for f in sorted(run.glob("*_xmin*_dust*.csv")):
    mode, x, du = re.match(r"(rel|tx)_xmin([\d.e-]+)_dust(\d+)\.csv", f.name).groups()
    d = pd.read_csv(f)
    d["mode"], d["x_min"], d["dust"] = mode, float(x), int(du)
    frames.append(d)
df = pd.concat(frames)

fig, axes = plt.subplots(1, 3, figsize=(16, 5))
for ax, col, title in zip(axes, ["super_self", "bencina_self", "nnz"],
                          ["autopropiedad supermercado", "autopropiedad bencinera", "entradas totales (nnz)"]):
    for (mode, x, du), g in df.groupby(["mode", "x_min", "dust"]):
        ax.plot(g.day, g[col], ls="-" if mode == "rel" else ":", label=f"{mode} x_min={x:g} θ={du}")
    ax.set_title(title)
    ax.set_xlabel("día")
axes[0].legend(fontsize=6)
fig.tight_layout()
fig.savefig(run / "comercio.png", dpi=110)

last = df.sort_values("day").groupby(["mode", "x_min", "dust"]).tail(1)
cols = ["mode", "x_min", "dust", "super_self", "super_owners", "super_entries", "bencina_self",
        "person_self_p10", "person_self_p50", "person_entries_p99", "entries_mean", "ns_per_exchange"]
print(last.sort_values(["dust", "mode", "x_min"])[cols].to_string(index=False, float_format=lambda v: f"{v:.4g}"))

# dl-sim

Simulators for **DL (Distribution Layer)**, the ledger proposed by [We Own Each Other](https://weowneachother.surge.sh).
In DL, when two accounts trade they also swap a small slice of each other. Each account then passes the income it
declares on to whoever owns a piece of it, and so on through the ownership graph.

This repository asks whether that does what we hope: who ends up owning what, what it costs, and how it can be
attacked. Several answers so far are unfavourable, and they are listed below with the rest.

**Status: research code.** It is not a wallet, a node or a live network. There is no token. Nothing here is a forecast.

## Quick start

You need a recent stable Rust (tested with 1.91) and a C compiler. Run everything from the root of the repository.

```sh
cargo test                                                                            # consensus rules + published results
cargo run --release --bin economia -- scenarios/tuvalu_smoke.toml                     # 10% of Tuvalu, 90 days: seconds
cargo run --release --bin crecimiento -- scenarios/crecimiento/v6_smoke.toml          # growth model: seconds
xdg-open viewer/index.html                                                            # the island, in a browser
```

Results go to `runs/<name>/` as CSV and JSON. Every run is seeded: the same scenario gives the same numbers, apart
from the timing columns. Full sweeps take from half an hour to many hours; start with the `*_smoke.toml` files.

## What is here

| Path | Contents |
|---|---|
| `crates/dl-core` | The consensus rules: exchange, ownership, reputation, income cascade, fines. Deterministic, integers only. |
| `crates/dl-sim` | Eight simulators that run on those rules. See [docs/MODELS.md](docs/MODELS.md). |
| `scenarios/` | Inputs, one TOML file per experiment. |
| `data/` | The published figures behind the Tuvalu and Samoa scenarios, with a source for each. |
| `analysis/` | Python scripts that summarise the runs (`pip install -r analysis/requirements.txt`). |
| `viewer/` | A map of Tuvalu that replays six recorded runs. |

## What we have found so far

Details, scenarios and caveats are in [docs/RESULTS.md](docs/RESULTS.md).

- **Inequality falls in the calibrated economy.** With everyone in, Tuvalu's Gini goes from 0.42 to 0.32–0.34 over a
  year. Moving the same amount of money as an equal dividend per adult gives 0.32, so the effect is not unique to DL.
- **Adoption tips.** It ends near 100% or stays where it started. When it stalls, almost nothing changes.
- **Redistribution is not free.** When owners respond to keeping less, output falls. How much depends on
  parameters nobody has measured.
- **Our first Sybil defence was wrong.** Fake accounts could take half of the consensus for nothing. The rule was
  replaced, and the test suite keeps the broken case.
- **Full evasion still pays.** A seller who hides every sale and holds nothing else earns twice as much. This is open.

## Help wanted

[TASKS.md](TASKS.md) has eight defined tasks, from an afternoon to a research question. The most useful thing you can
do is break something: find an attack, an assumption that decides a result, or a number you cannot reproduce. See
[CONTRIBUTING.md](CONTRIBUTING.md), or come and talk at [t.me/weowneachother](https://t.me/weowneachother).

Most code comments and the `data/` notes are in Spanish. Issues and pull requests are welcome in English or Spanish.
Comments cite a design document and literature notes (`DESIGN.md`, `SIM_ECONOMIA.md` and others) that are not in this
repository; `docs/` covers what you need to work on the simulators.

## License

[Apache-2.0](LICENSE). The figures in `data/` come from the cited publications, which keep their own terms.

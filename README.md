# dl-sim

Simulators for **DL (Distribution Layer)**, the ledger proposed by [We Own Each Other](https://weowneachother.surge.sh).

AI is concentrating the income that comes from owning things. DL spreads the ownership itself. When two accounts trade,
they also swap a small slice of each other. Each account then passes the income it declares on to whoever owns a piece
of it, and so on through the ownership graph. There is no budget and no one in charge of handing it out: people become
owners of the economy by taking part in it.

This repository tests that idea on the real consensus rules, inside economies calibrated with published data.

**Status: research code.** It is not a wallet, a node or a live network. There is no token. These are simulations, not
forecasts.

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
| `crates/dl-economy` | The model behind `economia` as a library: advances month by month, also in a browser. |
| `crates/dl-sim` | Eight simulators that run on those rules. See [docs/MODELS.md](docs/MODELS.md). |
| `scenarios/` | Inputs, one TOML file per experiment. |
| `data/` | The published figures behind the Tuvalu and Samoa scenarios, with a source for each. |
| `analysis/` | Python scripts that summarise the runs (`pip install -r analysis/requirements.txt`). |
| `viewer/` | A map of Tuvalu that replays six recorded runs. |

## What the simulations show

- **Inequality falls by about a fifth.** In a calibrated Tuvalu with everyone in, the Gini goes from 0.42 to 0.32–0.34
  within a year, across every setting we tried.
- **Poverty falls and the middle gains.** Relative poverty goes from 24% to 16–19%, and median income rises 10–17%.
- **It matches an equal dividend for every adult, without a budget.** Moving the same money, DL equalises as much as
  that dividend, and more than a progressive schedule, profit sharing with employees or a consumer co-operative.
- **It can take off from a small start.** Adoption has a tipping point. With middling thresholds it is 10–20% of
  accounts, and under 2% if a large employer such as the State pays wages through DL.
- **It holds at scale.** The results barely move with a population 3, 10 or 30 times larger.
- **Fake accounts get almost nothing.** With the current rule, 3,000 fakes among 3,000 honest accounts hold under 0.2%
  of the reputation.

These come from models, and the models have limits. Hiding every sale still pays, output falls if owners work less when
they keep less, and some deciding parameters have not been measured. [docs/RESULTS.md](docs/RESULTS.md) has every result,
for and against, with its scenario and caveats.

## Help wanted

[TASKS.md](TASKS.md) has seven defined tasks, from an afternoon to a research question. The most useful thing you can
do is break something: find an attack, an assumption that decides a result, or a number you cannot reproduce. See
[CONTRIBUTING.md](CONTRIBUTING.md), or come and talk at [t.me/weowneachother](https://t.me/weowneachother).

Comments cite a design document and literature notes (`DESIGN.md`, `SIM_ECONOMIA.md` and others) that are not in this
repository; `docs/` covers what you need to work on the simulators. Some program, column and scenario names are in
Spanish, because the recorded results depend on them; [docs/MODELS.md](docs/MODELS.md) has a glossary.

## License

[Apache-2.0](LICENSE). The figures in `data/` come from the cited publications, which keep their own terms.

# The models

All simulators share the rules in `crates/dl-core`. Agents' behaviour may use floating point; the ledger never does.

## The rules in brief

- Every account is born divided into 10⁸ units (`U`) and owns all of itself.
- `exchange(a, b, x_a, x_b)`: each side gives the other a fraction of its whole portfolio, at least `x_min`. With
  `min_per_relation`, the minimum applies to the first trade between a pair, not to every trade.
- **Endorsed shares.** Shares received in a trade carry reputation. Donated shares do not.
- **Reputation** flows from owned to owner, PageRank-style, in 32 fixed-point iterations. The seed is the endorsed
  portfolio of the genesis account (`Teleport::GenesisPortfolio`).
- **Cascade.** Declared income is split among the account's owners, then among their owners, down to a dust limit.
- **Reserve.** An account can lock part of its self-ownership, up to `reserve_max`.

## The binaries

| Binary | Question | Start with |
|---|---|---|
| `dl-sim` | How does ownership spread, and how big does the state get? | `scenarios/smoke.toml` |
| `comercio` | What happens to shops with very many customers? | `scenarios/comercio_smoke.toml` |
| `reputacion` | What do Sybils and donation attacks achieve? What does reputation cost to compute? | `scenarios/reputacion.toml` |
| `epocas` | How do the ways of seeding reputation behave over many epochs? | `scenarios/epocas.toml` |
| `sanciones` | Do fines make hiding sales a bad deal? | `scenarios/sanciones.toml` |
| `economia` | What changes in a whole small economy over a year or two? | `scenarios/tuvalu_smoke.toml` |
| `crecimiento` | What changes over 20–40 years, when people respond? | `scenarios/crecimiento/v6_smoke.toml` |
| `costo_tx` | How long does an exchange take to validate? (no scenario) | |

### `economia`

Households, firms by sector, the State and the outside world, set to match published totals for Tuvalu or Samoa.
Every purchase between two DL accounts is a real `exchange`. Output has `base` (without DL), `dl`, and four
counterfactuals that move the same amount of money in another way: an equal dividend per adult (`cf_div`), a
progressive schedule (`cf_tax`), a share for employees (`cf_share`) and a consumer co-operative (`cf_coop`).

Income does not feed back into spending, so total output is the same with and without DL **by construction**. Adoption
can be total from day one or follow a threshold model (`[adopt]`). Add `--trace` to record a run for the viewer.

The model is a library, `crates/dl-economy`. `Economy::new` reads a scenario, `advance_month` returns the incomes and
indicators of that month, and between months you can change the slice (`set_slice`), lower the reserve
(`lower_reserve`; the rules do not allow raising it) or take the government in or out (`set_government`). It builds for
`wasm32-unknown-unknown`.

### `crecimiento`

The same economy with behaviour: owners declare less, work less or invest less when they keep less; households save
and change their hours. Each regime runs as a separate economy with the same seed:

- `none`: no redistribution.
- `dl:x_min:x_ag:wage_share[:floor:ace]`: DL. `x_ag` scales the slice given per purchase, `wage_share` is the part of
  wages that enters the cascade, `floor` is what the owner keeps first, and `ace` leaves out a normal return on capital.
- `div:rate[:ace]` and `prog:rate`: reference regimes, a flat levy on distributed profit and a progressive one on
  income, both returned equally per adult.

Parameters that decide results: `eps_real` (owner effort), `eps_shift` (profit relabelled as wages), `eta` (whether
investment responds) and `salience` (how much of the DL share people perceive). The header of `crecimiento.rs` lists
the rest by version.

## Spanish names you will meet

| Name | Meaning | Name | Meaning |
|---|---|---|---|
| `comercio` | shops, trade | `estrella` | star (attack) |
| `reputacion` | reputation | `granja` | farm (dense ring of fakes) |
| `epocas` | epochs | `granja_aval` | farm with a bought endorsement |
| `sanciones` | penalties | `uniforme`, `genesis`, `previa` | how reputation is seeded |
| `economia` | economy | `prueba` | one offence per proven invoice |
| `crecimiento` | growth | `epoca`, `epoca_hist` | one offence per epoch, without or with memory |
| `sociedad` | society | `multa:M` | fine of M times the amount proven |
| `almacen` | grocery shop | `empresas_publicas` | public companies |
| `pesca_local` | local fishing | `DATOS.md` | data notes and sources |

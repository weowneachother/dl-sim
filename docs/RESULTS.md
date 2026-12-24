# Results so far

Numbers from our runs between October and December 2026. The tests in `crates/dl-sim/tests/published.rs` check the
items marked ✓ at small scale. If you get something different, please open an issue.

## Reputation and Sybils — `reputacion`, `epocas`

3,000 honest accounts; the attacker starts from the account of median reputation and creates N fakes.

| Fakes | Their reputation, uniform seed ✓ | Their reputation, genesis seed ✓ |
|---|---|---|
| 100 | 3.3% | 0.08% |
| 1,000 | 25% | 0.09% |
| 3,000 | **50%** | 0.09% |

- The original rule seeded reputation equally over all active accounts. Fakes captured N/(n+N) of it for free, because
  the attacker only gives shares to their own fakes. **That rule was refuted and dropped.**
- Seeding from the previous epoch also failed: the farm kept growing, to 13.6% after 80 epochs.
- The current rule seeds from the endorsed portfolio of the genesis account. Fakes stay under 0.2%
  (`epocas_largo.toml`). The price is more concentration among honest accounts: a Gini of 0.44, against 0.15 with the
  uniform seed.
- Donated shares buy no reputation ✓.

## Hiding sales — `sanciones`

- **Hiding everything pays** ✓. With half of yourself still your own, evading every sale doubles your income, whatever
  the chance of being reported, unless you hold shares in others that can be taken.
- A penalty counted per invoice ruins honest shops that make mistakes. A fine proportional to the proven amount does not.
- What matters is the fine multiplier times the chance of being reported (`sanciones_multa.toml`). Partial evasion
  stops paying at around 10. Full evasion also needs holdings worth taking.
- In the Tuvalu sweep, fines recovered only 0.06–0.51 of what evasion earned. **This misses our target.**

## A whole economy — `economia`

Tuvalu at full scale, one year, everyone in from day one, 48 runs (`tuvalu_sweep.toml`):

| | Gini |
|---|---|
| Without DL (published range: 0.39–0.43) | 0.416 |
| DL, over all parameters tried | 0.316–0.340 |
| Same money, equal dividend per adult | 0.324 |
| Same money, share for employees | 0.351 |
| Same money, progressive schedule | 0.360 |
| Same money, consumer co-operative | 0.371 |

- Relative poverty falls from 24% to 16–19%. Median income rises 10–17%.
- **DL ties with an equal dividend.** This model gives no reason to prefer it on distribution alone.
- **Adoption has a tipping point** (`tuvalu_adopcion.toml`). It ends near 100% or stays put. With middling thresholds
  the critical mass is 10–20%, or under 2% if the State pays wages through DL. Adoption is free and irreversible in
  the model, which flatters it.
- The indicators barely move with population ×3, ×10 and ×30.
- **Known miss:** the poorest fifth gets 4.2% of income without DL. The published figure is about 6% (HIES 2022). Until
  December 2026 this page said 7.5%, which we could not find in the survey reports. The model counts households and the
  survey counts people, so part of the gap may be the measure.

In an earlier, uncalibrated shop model, giving shares in proportion to the value of each purchase *raised* inequality.
The equalising force is the symmetric minimum per relationship: a shop has thousands, a person has a few.

## Growth over 20 years — `crecimiento`

Samoa at 2% scale. All of this depends on assumptions that nobody has estimated for DL.

- If owners do not work less when they keep less, DL costs about 0.1% of output.
- If they do (elasticity 0.2), the loss is about 3.5% with DL half-perceived. A 50% reserve brings it to 2.1% and keeps
  about two thirds of the effect on inequality.
- If investment responds too, a 50% reserve and a normal return left out of the cascade lower the loss from 8.6% to 2.1%.
- **Per point of Gini, the ranking depends on salience.** Felt at half its size, DL costs less than `div:0.6` and about
  the same as `prog:0.1`. Felt in full, it costs more than `prog:0.1`. We have no measurement of salience.
- If only some sectors join and their customers have no accounts, redistribution stays inside the circle, at no
  advantage over a levy on the same sectors. If the customers do have accounts, it was the cheapest option we tried
  (with DL half-perceived).

## Not modelled

Prices, firms entering, firms hoarding cash, lending for new ventures out of cascade income, the cost of adopting, and
the network itself (peers, blocks, real fees).

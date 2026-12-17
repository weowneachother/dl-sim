# Open tasks

Say you are taking one (an issue, or [Telegram](https://t.me/weowneachother)) so two people do not do the same work.

### 1. Translate the code comments — small
Comments and scenario notes are mostly in Spanish. One file per pull request.
**Done when:** the file reads in English, and output and column names are unchanged.

### 2. Get the poorest fifth right — small to medium
Without DL, the poorest 20% of simulated Tuvalu gets 4.2% of income; the published figure is 7.5%. Households with no
employed adult are too poor.
**Done when:** it is within one point of 7.5%, the Gini stays in 0.39–0.43, and each new parameter has a source or is
marked `[EST]`.

### 3. Make the island playable — medium
`viewer/` replays six recorded runs. Let visitors change something and see the result.
**Done when:** someone can set the slice per trade, the reserve and the share of early adopters, and watch a run computed
in their browser. Compiling `economia` to WebAssembly at 10% scale is one route.

### 4. Make the cascade faster — medium
Tuvalu ×30 (216,000 adults) takes almost nine hours on one thread. The income cascade is the likely place to start.
**Done when:** a full-scale run is at least three times faster on eight cores, with identical output.

### 5. Let people leave — medium
Adoption in `economia` is free and one-way. Add a cost of joining and a rule for leaving.
**Done when:** there is a scenario with both, off by default, and a note on how the tipping point moves.

### 6. Attack the reputation rule — research
We tried stars, dense farms and one bought endorsement against the genesis seed. Try better: bribed accounts, slow
infiltration, fakes that trade with real people, several attackers.
**Done when:** there is a new attack in `reputacion` or `epocas`, with the share it captures and what it costs. An attack
that works is the best outcome.

### 7. Make full evasion a bad deal — research
A seller who hides everything doubles their income. Find a rule that changes this without ruining honest mistakes, or
show that a voluntary system cannot have one.
**Done when:** `sanciones` has the rule as a new `count` mode, or there is a written argument.

### 8. Put evidence behind the parameters that decide — research
`salience`, `eps_real` and `eta` decide the growth results, and we chose them. No programming needed.
**Done when:** there is a range for one of them, with sources, and a run showing what it does to the ranking.

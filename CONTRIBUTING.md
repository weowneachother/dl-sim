# Contributing

Results against the design are as welcome as results for it.

1. Pick something from [TASKS.md](TASKS.md) or the [issues](https://github.com/weowneachother/dl-sim/issues), or open an issue describing what you want to try. Questions are welcome in the [Telegram group](https://t.me/weowneachother).
2. Run `cargo test` before you open a pull request.
3. Keep pull requests to one thing.

**Changing a model**
- New behaviour is off by default, so that earlier scenarios still give the same numbers.
- Say which results change and by how much. Update `docs/RESULTS.md` if they are listed there.
- If a test in `published.rs` fails, do not adjust it to pass. Explain why the result changed.

**Changing `dl-core`**
- These are consensus rules: no floats, no randomness, nothing that depends on iteration order.
- Open an issue first. Changes need a reason that a simulation can show.

**Data**
- Every number needs a source, or the mark `[EST]` if it is an estimate.
- Published aggregates only. No personal data or survey microdata.

**Large runs.** Nobody expects you to pay for computing. Send the scenario and a small-scale result.

Using AI tools is fine. You are responsible for understanding what you send.

Contributions are licensed under [Apache-2.0](LICENSE), as section 5 of the license describes.

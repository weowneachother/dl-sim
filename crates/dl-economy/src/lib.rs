//! Full economy (SIM_ECONOMIA.md): households, firms by sector, government and external sector, calibrated with real
//! data (E1–E4). Each payment is an `EXCHANGE`; declared profit is distributed in a cascade (§8b.2) and compared
//! against the same economy without DL (all the profit goes to the owner).
//!
//! The library advances the economy step by step and does not touch files or clocks, so it also runs in a browser
//! (`wasm32-unknown-unknown`). The `economia` binary of `dl-sim` runs whole scenarios with it and writes the results.
//!
//! ```
//! use dl_economy::{Economy, Scenario};
//!
//! let scenario = Scenario::from_toml(include_str!("../../../scenarios/tuvalu_smoke.toml")).unwrap();
//! let mut economy = Economy::new(scenario, 7);
//! let first = economy.advance_month();
//! economy.set_slice(0.02); // from now on each purchase swaps 2%
//! let second = economy.advance_month();
//! assert_eq!((first.day, second.day), (30, 60));
//! println!("Gini {:.3} without DL, {:.3} with DL", second.without_dl.gini, second.with_dl.gini);
//! ```

mod economy;
mod scenario;
mod stats;
mod trace;

pub use dl_core;
pub use economy::{Adult, Biz, Counterfactuals, Economy, Reputation, Snapshot};
pub use scenario::{Adopt, Attack, Dl, External, Gov, Households, Kind, Pop, Scenario, Sweep};
pub use stats::Metrics;

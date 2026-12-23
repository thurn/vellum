//! What a permanent with a station symbol shows of its charge counters.

use serde::{Deserialize, Serialize};

/// The charge counters on a permanent with at least one station symbol ([CR 722.2a]):
/// "“{N+}[abilities]” means “As long as this permanent has N or more charge counters on it, it
/// has [abilities].”"
///
/// [CR 722.2a]: https://yawgatog.com/resources/magic-rules/#R7222a
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationView {
    pub counters: u64,
    /// Its station symbols, in the card's order.
    pub symbols: Vec<StationSymbol>,
}

/// One station symbol of a permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationSymbol {
    /// The N of "N+".
    pub threshold: u32,
    /// The permanent has at least that many charge counters.
    pub reached: bool,
}

impl StationView {
    /// The view of `counters` charge counters under symbols with these `thresholds`, or none for
    /// a permanent with no symbol.
    #[must_use]
    pub fn of(counters: u64, thresholds: impl IntoIterator<Item = u32>) -> Option<Self> {
        let symbols: Vec<_> = thresholds
            .into_iter()
            .map(|threshold| StationSymbol {
                threshold,
                reached: counters >= u64::from(threshold),
            })
            .collect();
        (!symbols.is_empty()).then_some(Self { counters, symbols })
    }

    /// Shows `counters` charge counters instead.
    pub fn recount(&mut self, counters: u64) {
        self.counters = counters;
        for symbol in &mut self.symbols {
            symbol.reached = counters >= u64::from(symbol.threshold);
        }
    }

    /// Whether any of its symbols is reached.
    #[must_use]
    pub fn reached(&self) -> bool {
        self.symbols.iter().any(|symbol| symbol.reached)
    }
}

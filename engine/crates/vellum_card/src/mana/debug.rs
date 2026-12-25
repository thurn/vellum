//! How a mana cost prints for debugging.

use super::{HybridCounts as _, ManaCost, SymbolCount};

/// Every field, but `hybrid` only where the cost has a hybrid symbol and `phyrexian` only
/// where it has a Phyrexian one, and `colorless_pays_colored` only where it is set: a cost of none prints as it did before costs held them,
/// which names of mutants and test expectations quote.
impl<N: std::fmt::Debug, S: SymbolCount> std::fmt::Debug for ManaCost<N, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("ManaCost");
        d.field("generic", &self.generic)
            .field("symbols", &self.symbols)
            .field("x", &self.x);
        if self.hybrid.has_pairs() || self.hybrid.has_monocolored() {
            d.field("hybrid", &self.hybrid);
        }
        if self.phyrexian() > 0 {
            d.field("phyrexian", &self.phyrexian());
        }
        if self.colorless_pays_colored() {
            d.field("colorless_pays_colored", &true);
        }
        d.finish()
    }
}

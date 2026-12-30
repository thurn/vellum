//! How a mana cost prints for debugging.

use super::{HybridCounts as _, ManaColor, ManaCost, SymbolCount};

/// Every field, but `hybrid` only where the cost has a hybrid symbol and `phyrexian` only
/// where it has a Phyrexian one, `phyrexian_color` only where it has another color too, `snow` only where it has an {S}, and `colorless_pays_colored` only where it is set: a cost of none prints as it did before costs held them,
/// which names of mutants and test expectations quote.
impl<N: std::fmt::Debug, S: SymbolCount> std::fmt::Debug for ManaCost<N, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("ManaCost");
        d.field("generic", &self.generic)
            .field("symbols", &self.symbols)
            .field("x", &self.x);
        if self.hybrid.has_pairs()
            || self.hybrid.has_monocolored()
            || self.hybrid.has_colorless_hybrid()
        {
            d.field("hybrid", &self.hybrid);
        }
        if self.phyrexian() > 0 {
            d.field("phyrexian", &self.phyrexian());
        }
        if let Some(color) = self.hybrid.named_phyrexian_color() {
            d.field("phyrexian_color", &ManaColor::ALL[usize::from(color)]);
        }
        if self.snow() > 0 {
            d.field("snow", &self.snow());
        }
        if self.hybrid.takes_colorless() {
            d.field("colorless_pays_colored", &true);
        }
        if let Some(color) = self.hybrid.only_color() {
            d.field("only_color", &ManaColor::ALL[usize::from(color)]);
        }
        d.finish()
    }
}

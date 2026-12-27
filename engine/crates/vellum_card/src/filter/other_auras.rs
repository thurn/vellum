//! Which filters ask for an Aura other than their source.

use crate::filter::Filter;

impl Filter {
    /// Whether it asks for an Aura other than the filter's source ([`Filter::EnchantedByAnother`]),
    /// by itself or as one part of a conjunction, which is where a target may say it. "Enchant
    /// creature with another Aura attached to it" restricts the Aura twice ([CR 702.5a]): "The
    /// enchant ability restricts what an Aura spell can target and what an Aura can enchant." An
    /// Aura on the battlefield is attached to its own host, so whoever reads the filter passes that
    /// Aura as X, as `vellum_kernel::filter::object_as_x` writes it, to leave it out. With X 0
    /// there is no source, and any Aura passes.
    ///
    /// [CR 702.5a]: https://yawgatog.com/resources/magic-rules/#R7025a
    pub const fn reads_other_auras(&self) -> bool {
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_other_auras() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        matches!(self, Filter::EnchantedByAnother)
    }
}

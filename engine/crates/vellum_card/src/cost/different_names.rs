//! The part of a cost paid with several permanents that all have different names.

use super::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Sacrifice `n` [filter]s with different names" ([`Measure::DifferentNames`]), for `n` of 2
    /// or more, sacrificed together as the cost is paid. Transmutation Font.
    pub const fn sacrifice_different_names(filter: Filter, n: u8) -> CostPart {
        assert!(n >= 2, "one permanent differs in name from no other");
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::DifferentNames(n),
            },
        )
    }
}

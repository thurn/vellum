//! Costs that untap permanents their payer chooses.

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Untap N tapped [filter]s you control" ([CR 701.26b]): "To untap a permanent, rotate it
    /// back to the upright position from a sideways position. Only tapped permanents can be
    /// untapped." So a permanent that is untapped as the part is paid never pays it, and one
    /// tapped for mana while the ability is activated does, as mana abilities are activated before
    /// costs are paid ([CR 601.2g]). Halo Fountain.
    ///
    /// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
    /// [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b
    pub const fn untap_n(filter: Filter, n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Untap,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(n),
            },
        )
    }
}

impl Cost {
    /// The chosen permanents an untap part takes ([`CostPart::untap_n`]).
    pub fn chosen_untap(&self) -> Option<&'static Chosen> {
        if !self.chooses() {
            return None;
        }
        self.parts().iter().find_map(|part| {
            if let CostPart::Chosen(CostAction::Untap, chosen) = part {
                Some(chosen)
            } else {
                None
            }
        })
    }
}

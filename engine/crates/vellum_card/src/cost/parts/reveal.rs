//! The parts that reveal cards in the payer's hand.

use super::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Reveal a [filter] card from your hand".
    pub const fn reveal(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Reveal any number of [filter] cards in your hand", none if the player likes. The effect
    /// counts them as [`crate::Amount::Count`] of [`Objects::Paid`]. Rosheen, Roaring Prophet's
    /// mana ability reveals them as it resolves, which nobody can tell from paying a cost, as such an
    /// ability resolves at once (see
    /// [CR 605.3b](https://yawgatog.com/resources/magic-rules/#R6053b)): "it resolves immediately
    /// after it is activated."
    pub const fn reveal_any_number(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                filter,
                other: false,
                measure: Measure::AtLeast(0),
            },
        )
    }
}

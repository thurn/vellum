//! The cost that puts cards opponents own from exile into those players' graveyards.

use super::{Chosen, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Put a card an opponent owns from exile into that player's graveyard", or for `n` of 2 or
    /// more "put N cards your opponents own from exile into their owners' graveyards". The cards
    /// are different ones and may have different owners. Any card in exile will do: it need not have been
    /// exiled by the payer, and one that lies face down there is taken at random from the cards
    /// exiled with it ([CR 406.4]): "they may choose a pile of face-down exiled cards, and then a
    /// card is chosen at random from within that pile". Processor Assault.
    ///
    /// [CR 406.4]: https://yawgatog.com/resources/magic-rules/#R4064
    pub const fn process(n: u8) -> CostPart {
        assert!(n > 0, "a cost that processes takes at least one card");
        CostPart::Chosen(
            CostAction::Process,
            Chosen {
                zone: Zone::Exile,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(n),
            },
        )
    }

    /// Whether it puts cards opponents own from exile into their graveyards
    /// ([`CostPart::process`]), alone or as one of a choice of costs.
    pub fn processes(&self) -> bool {
        if let CostPart::OneOf(costs) = self {
            return (costs.iter())
                .flat_map(super::Cost::parts)
                .any(CostPart::processes);
        }
        matches!(self, CostPart::Chosen(CostAction::Process, _))
    }
}

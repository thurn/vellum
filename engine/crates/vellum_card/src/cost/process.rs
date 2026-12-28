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
    /// card is chosen at random from within that pile". It is an additional cost of a spell, a cost to activate, or one that an effect
    /// offers alone as it resolves ([`crate::effect::build::may_pay_cost`]). Processor Assault,
    /// Cryptic Cruiser and Ulamog's Nullifier.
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

    /// "Exile a [filter] card from a graveyard" (any player's graveyard, see [CR 701.13a]).
    /// Thelon of Havenwood.
    ///
    /// [CR 701.13a]: https://yawgatog.com/resources/magic-rules/#R70113a
    pub const fn exile_from_any_graveyard(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::ExileAny,
            Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::Count(1),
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
        self.is_process()
    }

    /// Whether it is a [`CostPart::process`] and no choice of costs with one.
    pub(crate) const fn is_process(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::Process,
                Chosen {
                    zone: Zone::Exile,
                    measure: Measure::Count(1..),
                    ..
                }
            )
        )
    }
}

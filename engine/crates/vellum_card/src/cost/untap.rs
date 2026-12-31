//! Costs that untap permanents their payer chooses.

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Untap N tapped [filter]s you control" ([CR 701.26b]): "To untap a permanent, rotate it
    /// back to the upright position from a sideways position. Only tapped permanents can be
    /// untapped." So a permanent that is untapped as the part is paid never pays it, and one
    /// tapped for mana while the ability is activated does, as mana abilities are activated before
    /// costs are paid ([CR 601.2g]). Halo Fountain.
    ///
    /// A filter that says whose they are, [`Filter::Whose`] of [`Players::EachOpponent`], takes
    /// permanents an opponent controls instead ([`Chosen::is_of_opponents`]): "Untap a tapped land
    /// an opponent controls". They are chosen as the cost is paid and are no targets. Benthic
    /// Explorers.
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

impl Chosen {
    /// Whether its filter says that an opponent of the player who pays controls what it takes, as
    /// only a cost that untaps permanents may ([`CostPart::untap_n`]). Every other cost is paid with
    /// what the player has ([CR 118.3]): "A player can't pay a cost without having the necessary
    /// resources to pay it fully."
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    pub const fn is_of_opponents(&self) -> bool {
        const fn says(filter: &Filter) -> bool {
            if let Filter::All(filters) = filter {
                let mut i = 0;
                while i < filters.len() {
                    if says(&filters[i]) {
                        return true;
                    }
                    i += 1;
                }
                return false;
            }
            matches!(filter, Filter::Whose(Players::EachOpponent))
        }
        says(&self.filter)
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

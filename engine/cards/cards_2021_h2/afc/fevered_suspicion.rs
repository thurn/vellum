// Generated from the card store by `just card header`: notes go below the end marker.
//! Fevered Suspicion {6}{B}{R}
//! Sorcery
//!
//! Each opponent exiles cards from the top of their library until they exile a nonland card. You
//! may cast any number of spells from among those nonland cards without paying their mana costs.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::FeveredSuspicion
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            for_each_player(
                each_opponent(),
                &Effect::ExileUntil {
                    player: Players::ThatPlayer,
                    matching: ExileMatch::Card {
                        filter: NONLAND,
                        below: None,
                    },
                    when_found: &Effect::NOTHING,
                },
            ),
            may_cast_any_number_of_free(you(), matching(&Objects::ExiledThisWay, NONLAND)),
        ])),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the Infinite {8}{U}{U}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the number of cards in your library, then put a card from your hand on top
//! of your library. You have no maximum hand size until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheInfinite
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Count(&library_of(&Players::You)),
        },
        put_back(you(), 1),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                when: When::AsUsual,
            },
            Duration::UntilYourNextTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

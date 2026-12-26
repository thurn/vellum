// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Tide {2}{U}{U}
//! Sorcery
//!
//! Each player chooses a nonland permanent they control. Return all nonland permanents not chosen
//! this way to their owners' hands. Then you draw a card for each opponent who has more cards in
//! their hand than you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONLAND_PERMANENTS: Objects = permanents(nonland());

pub static CARD: CardDef = Printed::ConsumingTide
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &choose(
                that_player(),
                permanents_controlled_by(&that_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
        ),
        return_to_hand(except_those(&NONLAND_PERMANENTS)),
        Effect::Draw {
            player: Players::You,
            count: Amount::PlayersWithMore(
                Players::EachOpponent,
                &Amount::Count(&hand_of(&Players::You)),
            ),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

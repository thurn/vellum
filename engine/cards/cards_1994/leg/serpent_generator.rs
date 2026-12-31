// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent Generator {6}
//! Artifact
//!
//! {4}, {T}: Create a 1/1 colorless Snake artifact creature token. It has "Whenever this creature
//! deals damage to a player, that player gets a poison counter." (A player with ten or more poison
//! counters loses the game.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SNAKE: CardDef = Token::SnakeToken
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .effect(&add_player_counters(that_player(), CounterKind::Poison, 1))])
    .card();

pub static CARD: CardDef = Printed::SerpentGenerator
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &SNAKE,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

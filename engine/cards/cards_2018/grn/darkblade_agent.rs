// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkblade Agent {1}{U}{B}
//! Creature — Human Assassin, 2/3
//!
//! As long as you've surveilled this turn, this creature has deathtouch and "Whenever this creature
//! deals combat damage to a player, you draw a card."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkbladeAgent
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::Surveiled, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::AddKeywords(Keywords::DEATHTOUCH),
            Modification::grant(0),
        ],
    })])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

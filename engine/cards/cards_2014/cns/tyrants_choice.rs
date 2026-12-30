// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant's Choice {1}{B}
//! Sorcery
//!
//! Will of the council — Starting with you, each player votes for death or torture. If death gets
//! more votes, each opponent sacrifices a creature of their choice. If torture gets more votes or
//! the vote is tied, each opponent loses 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEATH: Amount = Amount::Votes(0);
const TORTURE: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::TyrantsChoice
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["death", "torture"],
        &if_else(
            Condition::Compare(DEATH, Comparison::MoreThan, TORTURE),
            &sacrifice_chosen(Players::EachOpponent, creature(), 1),
            &lose_life(Players::EachOpponent, 4),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullcage {4}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, this artifact deals 2 damage to that player unless
//! they have exactly three or exactly four cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skullcage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &if_then(
                Condition::Not(&Condition::Any(&[
                    Condition::Compare(
                        Amount::Count(&hand_of(&Players::ThatPlayer)),
                        Comparison::Equal,
                        Amount::Fixed(3),
                    ),
                    Condition::Compare(
                        Amount::Count(&hand_of(&Players::ThatPlayer)),
                        Comparison::Equal,
                        Amount::Fixed(4),
                    ),
                ])),
                &deal_damage_to(that_player(), 2),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

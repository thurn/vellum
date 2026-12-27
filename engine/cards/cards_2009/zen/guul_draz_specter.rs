// Generated from the card store by `just card header`: notes go below the end marker.
//! Guul Draz Specter {2}{B}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! This creature gets +3/+3 as long as an opponent has no cards in hand.
//! Whenever this creature deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuulDrazSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Fewest(
                    Players::EachOpponent,
                    &Amount::Count(&hand_of(&Players::You)),
                ),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrieking Affliction {B}
//! Enchantment
//!
//! At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand, they
//! lose 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekingAffliction
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtMost,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(that_player(), 3)),
    ])
    .card();

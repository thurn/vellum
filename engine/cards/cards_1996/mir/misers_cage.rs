// Generated from the card store by `just card header`: notes go below the end marker.
//! Misers' Cage {3}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, if that player has five or more cards in hand, this
//! artifact deals 2 damage to that player.
// End of the generated card header.
// Provisional (unread 384dcb9270a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisersCage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

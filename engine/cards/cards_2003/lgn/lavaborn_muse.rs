// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavaborn Muse {3}{R}
//! Creature — Spirit, 3/3
//!
//! At the beginning of each opponent's upkeep, if that player has two or fewer cards in hand, this
//! creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (unread c8dcde729087, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavabornMuse
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtMost,
                Amount::Fixed(2),
            ))
            .effect(&deal_damage_to(that_player(), 3)),
    ])
    .card();

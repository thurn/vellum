// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebony Owl Netsuke {2}
//! Artifact
//!
//! At the beginning of each opponent's upkeep, if that player has seven or more cards in hand, this
//! artifact deals 4 damage to that player.
// End of the generated card header.
// Provisional (unread 847c693a7889, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonyOwlNetsuke
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&deal_damage_to(that_player(), 4)),
    ])
    .card();

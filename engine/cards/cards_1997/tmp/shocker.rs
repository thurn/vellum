// Generated from the card store by `just card header`: notes go below the end marker.
//! Shocker {1}{R}
//! Creature — Insect, 1/1
//!
//! Whenever this creature deals damage to a player, that player discards all the cards in their
//! hand, then draws that many cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shocker
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Discard {
                player: that_player(),
                count: Amount::Count(&hand_of(&Players::ThatPlayer)),
            },
            Effect::Draw {
                player: that_player(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .card();

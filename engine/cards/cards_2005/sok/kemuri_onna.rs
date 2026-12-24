// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemuri-Onna {4}{B}
//! Creature — Spirit, 3/3
//!
//! When this creature enters, target player discards a card.
//! Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 3c2dc3032eae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KemuriOnna
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();

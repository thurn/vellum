// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiri-Onna {4}{U}
//! Creature — Spirit, 2/2
//!
//! When this creature enters, return target creature to its owner's hand.
//! Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 96211c617ada, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiriOnna
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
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

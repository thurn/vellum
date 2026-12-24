// Generated from the card store by `just card header`: notes go below the end marker.
//! Haru-Onna {3}{G}
//! Creature — Spirit, 2/1
//!
//! When this creature enters, draw a card.
//! Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread ce0e21422734, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaruOnna
    .abilities(&[
        when_enters(&draw(you(), 1)),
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

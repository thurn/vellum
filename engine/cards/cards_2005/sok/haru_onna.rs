// Generated from the card store by `just card header`: notes go below the end marker.
//! Haru-Onna {3}{G}
//! Creature — Spirit, 2/1
//!
//! When this creature enters, draw a card.
//! Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Phase draft ce0e21422734: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

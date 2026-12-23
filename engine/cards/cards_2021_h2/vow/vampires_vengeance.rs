// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampires' Vengeance {2}{R}
//! Instant
//!
//! Vampires' Vengeance deals 2 damage to each non-Vampire creature. Create a Blood token. (It's an
//! artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft f82e79a38488: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::VampiresVengeance
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Vampire)),
            ]))),
            amount: Amount::Fixed(2),
        },
        create_tokens(you(), &BLOOD, 1),
    ]))])
    .card()
    .creating(&[&BLOOD]);

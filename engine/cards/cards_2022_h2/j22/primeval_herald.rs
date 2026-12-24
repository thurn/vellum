// Generated from the card store by `just card header`: notes go below the end marker.
//! Primeval Herald {3}{G}
//! Creature — Elf Scout, 3/1
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Whenever this creature enters or attacks, you may search your library for a basic land card, put
//! it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 0b38e3dab070, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ),
);

pub static CARD: CardDef = Printed::PrimevalHerald
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();

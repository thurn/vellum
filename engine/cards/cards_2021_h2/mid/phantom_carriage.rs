// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Carriage {4}{U}{U}
//! Creature — Spirit, 4/4
//!
//! Flying
//! When this creature enters, you may search your library for a card with flashback or disturb, put
//! it into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomCarriage
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[Filter::HasFlashback, Filter::HasDisturb]),
            Found::IntoGraveyard,
        ),
    ))])
    .card();

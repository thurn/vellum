// Generated from the card store by `just card header`: notes go below the end marker.
//! Iname, Death Aspect {4}{B}{B}
//! Legendary Creature — Spirit, 4/4
//!
//! When Iname enters, you may search your library for any number of Spirit cards, put them into
//! your graveyard, then shuffle.
// End of the generated card header.
// Provisional (unread 784c41782479, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InameDeathAspect
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Spirit),
            count: Amount::Fixed(u8::MAX),
            found: Found::IntoGraveyard,
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

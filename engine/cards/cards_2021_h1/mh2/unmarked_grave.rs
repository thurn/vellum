// Generated from the card store by `just card header`: notes go below the end marker.
//! Unmarked Grave {1}{B}
//! Sorcery
//!
//! Search your library for a nonlegendary card, put that card into your graveyard, then shuffle.
// End of the generated card header.
// Provisional (unread 1a88abd51de1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnmarkedGrave
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        Found::IntoGraveyard,
    ))])
    .card();

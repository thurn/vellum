// Generated from the card store by `just card header`: notes go below the end marker.
//! Farseek {1}{G}
//! Sorcery
//!
//! Search your library for a Plains, Island, Swamp, or Mountain card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 5833599c129c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Farseek
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

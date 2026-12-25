// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Visits {1}{G}
//! Sorcery
//!
//! Search your library for a Forest card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 78fe0588f2eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeVisits
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Forest),
        Found::OntoBattlefield,
    ))])
    .card();

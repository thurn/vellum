// Generated from the card store by `just card header`: notes go below the end marker.
//! Untamed Wilds {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread d74b46b0e4ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntamedWilds
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::ThatCardOntoBattlefield,
    ))])
    .card();

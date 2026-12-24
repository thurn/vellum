// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Gates {G}
//! Sorcery
//!
//! Search your library for a basic land card or Gate card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft 7a5cce961f50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenTheGates
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Filter::Subtype(Subtype::Gate),
        ]),
        Found::RevealToHand,
    ))])
    .card();

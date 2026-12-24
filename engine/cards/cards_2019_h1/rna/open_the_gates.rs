// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Gates {G}
//! Sorcery
//!
//! Search your library for a basic land card or Gate card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 7a5cce961f50, rulings, ui): `just set debt` says what is left to settle.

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

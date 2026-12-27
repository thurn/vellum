// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatecreeper Vine {1}{G}
//! Creature — Plant, 0/2
//!
//! Defender
//! When this creature enters, you may search your library for a basic land card or a Gate card,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 264a4b9b8b5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatecreeperVine
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Filter::Subtype(Subtype::Gate),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

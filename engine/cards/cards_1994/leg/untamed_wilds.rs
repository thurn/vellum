// Generated from the card store by `just card header`: notes go below the end marker.
//! Untamed Wilds {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Phase draft d74b46b0e4ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Map {1}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Phase draft 9ca112cfa725: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeMap
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();

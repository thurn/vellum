// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountainport Bell {1}
//! Artifact
//!
//! When this artifact enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
//! {1}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 6cca1ed6a21a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainportBell
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();

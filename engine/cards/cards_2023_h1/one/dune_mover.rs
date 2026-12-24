// Generated from the card store by `just card header`: notes go below the end marker.
//! Dune Mover {2}
//! Artifact Creature — Phyrexian Golem, 2/1
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature enters, you may search your library for a basic land card, reveal it, then
//! shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread e5a057a8da9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuneMover
    .abilities(&[
        Ability::toxic(1),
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
    ])
    .card();

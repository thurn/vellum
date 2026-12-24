// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Harbinger {G}
//! Creature — Treefolk Druid, 0/3
//!
//! When this creature enters, you may search your library for a Treefolk or Forest card, reveal it,
//! then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread de3cf740ddea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreefolkHarbinger
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Treefolk),
                Filter::Subtype(Subtype::Forest),
            ]),
            Found::RevealOnTopAfterShuffle,
        ),
    ))])
    .card();

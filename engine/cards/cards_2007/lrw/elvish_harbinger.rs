// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Harbinger {2}{G}
//! Creature — Elf Druid, 1/2
//!
//! When this creature enters, you may search your library for an Elf card, reveal it, then shuffle
//! and put that card on top.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread f801b3c00c0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHarbinger
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Elf),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Aberration {5}{G}
//! Creature — Elf Mutant, 4/5
//!
//! {T}: Add {G}{G}{G}.
//! Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 93735c0b46a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishAberration
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 3)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
    ])
    .card();

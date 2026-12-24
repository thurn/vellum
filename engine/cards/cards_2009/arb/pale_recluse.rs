// Generated from the card store by `just card header`: notes go below the end marker.
//! Pale Recluse {4}{G}{W}
//! Creature — Spider, 4/5
//!
//! Reach (This creature can block creatures with flying.)
//! Forestcycling {2}, plainscycling {2} ({2}, Discard this card: Search your library for a Forest
//! or Plains card, reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 219966ff8bb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaleRecluse
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Forest)),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();

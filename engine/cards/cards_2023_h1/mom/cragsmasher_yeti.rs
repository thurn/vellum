// Generated from the card store by `just card header`: notes go below the end marker.
//! Cragsmasher Yeti {4}{R}{R}
//! Creature — Yeti, 4/2
//!
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
//! Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's
//! another creature, it gains the following ability until end of turn.)
//! Trample
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CragsmasherYeti
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
        backup(&sequence(&backup_effects(
            2,
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
        ))),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher Sliver {3}{W}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +0/+2.
// End of the generated card header.
// Provisional (unread 030d849120bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();

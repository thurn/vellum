// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher Sliver {3}{W}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +0/+2.
// End of the generated card header.
// Phase draft 030d849120bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Assassin {U}{U}
//! Creature — Merfolk Assassin, 1/2
//!
//! {T}: Destroy target creature with islandwalk.
// End of the generated card header.
// Provisional (unread 5a15bf5655a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkAssassin
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::ISLANDWALK),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

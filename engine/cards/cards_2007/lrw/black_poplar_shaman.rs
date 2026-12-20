// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Poplar Shaman {2}{B}
//! Creature — Treefolk Shaman, 1/3
//!
//! {2}{B}: Regenerate target Treefolk.
// End of the generated card header.
// Phase draft 467ea6721a5f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackPoplarShaman
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Treefolk),
        ))
        .effect(&regenerate(target()))])
    .card();

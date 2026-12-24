// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Poplar Shaman {2}{B}
//! Creature — Treefolk Shaman, 1/3
//!
//! {2}{B}: Regenerate target Treefolk.
// End of the generated card header.
// Provisional (unread 467ea6721a5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackPoplarShaman
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Treefolk),
        ))
        .effect(&regenerate(target()))])
    .card();

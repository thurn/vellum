// Generated from the card store by `just card header`: notes go below the end marker.
//! Barl's Cage {4}
//! Artifact
//!
//! {3}: Target creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Phase draft ba53105e31b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarlsCage
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::creature())
        .effect(&skip_next_untap(target()))])
    .card();

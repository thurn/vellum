// Generated from the card store by `just card header`: notes go below the end marker.
//! Hisoka's Defiance {1}{U}
//! Instant
//!
//! Counter target Spirit or Arcane spell.
// End of the generated card header.
// Phase draft 99dc3b524cdb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HisokasDefiance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&counter(target()))])
    .card();

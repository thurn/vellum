// Generated from the card store by `just card header`: notes go below the end marker.
//! Hisoka's Defiance {1}{U}
//! Instant
//!
//! Counter target Spirit or Arcane spell.
// End of the generated card header.
// Provisional (unread 99dc3b524cdb, rulings, ui): `just set debt` says what is left to settle.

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

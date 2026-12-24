// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbor Elf {G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Untap target Forest.
// End of the generated card header.
// Provisional (unread a66939c6fd37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborElf
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Forest),
        ))
        .effect(&Effect::Untap(target()))])
    .card();

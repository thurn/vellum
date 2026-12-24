// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of Skybreak {1}{G}
//! Creature — Elf, 2/1
//!
//! {T}: Untap target creature.
// End of the generated card header.
// Provisional (unread 7d1159d12b1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfSkybreak
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();

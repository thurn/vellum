// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Custodian {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (unread aeaac6238a98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SanctumCustodian
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();

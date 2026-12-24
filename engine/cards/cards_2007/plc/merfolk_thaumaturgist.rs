// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Thaumaturgist {2}{U}
//! Creature — Merfolk Wizard, 1/2
//!
//! {T}: Switch target creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 94d24ce2af15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkThaumaturgist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        ))])
    .card();

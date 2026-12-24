// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Bladewarden {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! {T}: Target creature gets +X/+X until end of turn, where X is this creature's power.
// End of the generated card header.
// Phase draft e6068a10ab64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokBladewarden
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

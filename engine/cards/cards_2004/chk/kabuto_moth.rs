// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabuto Moth {2}{W}
//! Creature — Spirit, 1/2
//!
//! Flying
//! {T}: Target creature gets +1/+2 until end of turn.
// End of the generated card header.
// Phase draft b2b86bc34569: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KabutoMoth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        ))])
    .card();

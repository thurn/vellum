// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Heartstoker {2}{R}
//! Creature — Human Shaman, 2/2
//!
//! When this creature enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 593f522f2b32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokHeartstoker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Farbog Boneflinger {4}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 22236d49b6f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarbogBoneflinger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();

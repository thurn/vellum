// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Grove
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gets +1/+1 until end of turn.
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 56b30dd30e10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurntimberGrove
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();

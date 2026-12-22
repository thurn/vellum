// Generated from the card store by `just card header`: notes go below the end marker.
//! Teetering Peaks
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gets +2/+0 until end of turn.
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 7b161944b365: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeeteringPeaks
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();

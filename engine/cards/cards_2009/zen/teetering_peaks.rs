// Generated from the card store by `just card header`: notes go below the end marker.
//! Teetering Peaks
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gets +2/+0 until end of turn.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 7b161944b365, rulings, ui): `just set debt` says what is left to settle.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstone Bridge
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gets +1/+1 and gains vigilance until end of turn.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 14ec1b3e8126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstoneBridge
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();

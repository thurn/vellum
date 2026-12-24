// Generated from the card store by `just card header`: notes go below the end marker.
//! Looming Spires
//! Land
//!
//! This land enters tapped.
//! When this land enters, target creature gets +1/+1 and gains first strike until end of turn.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 7a6920109a3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoomingSpires
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();

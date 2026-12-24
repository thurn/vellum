// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhet-Crop Spearmaster {2}{W}
//! Creature — Human Warrior, 3/1
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+0 and gains first strike
//! until end of turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 6bd96aa973bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhetCropSpearmaster
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

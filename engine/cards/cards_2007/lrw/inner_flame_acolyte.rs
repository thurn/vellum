// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner-Flame Acolyte {1}{R}{R}
//! Creature — Elemental Shaman, 2/2
//!
//! When this creature enters, target creature gets +2/+0 and gains haste until end of turn.
//! Evoke {R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread de5a68269ba0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnerFlameAcolyte
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{R}"),
        parts: &[],
    }])
    .card();

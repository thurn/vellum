// Generated from the card store by `just card header`: notes go below the end marker.
//! Briarhorn {3}{G}
//! Creature — Elemental, 3/3
//!
//! Flash
//! When this creature enters, target creature gets +3/+3 until end of turn.
//! Evoke {1}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 5eca5b16c0fe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Briarhorn
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();

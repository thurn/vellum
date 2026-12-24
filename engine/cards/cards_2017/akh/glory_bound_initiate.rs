// Generated from the card store by `just card header`: notes go below the end marker.
//! Glory-Bound Initiate {1}{W}
//! Creature — Human Warrior, 3/1
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+3 and gains lifelink until
//! end of turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 3b4d871b2675, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloryBoundInitiate
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

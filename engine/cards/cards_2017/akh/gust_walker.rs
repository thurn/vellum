// Generated from the card store by `just card header`: notes go below the end marker.
//! Gust Walker {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+1 and gains flying until end
//! of turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 80555a38b304, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GustWalker
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberhorn Minotaur {3}{R}
//! Creature — Minotaur Warrior, 4/3
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+1 and gains menace until end
//! of turn. (An exerted creature won't untap during your next untap step. A creature with menace
//! can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 702dc95d1736, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberhornMinotaur
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

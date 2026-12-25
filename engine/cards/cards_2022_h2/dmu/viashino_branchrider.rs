// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Branchrider {R}
//! Creature — Lizard Warrior, 1/1
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! Haste
//! If this creature was kicked, it enters with two +1/+1 counters on it.
//! {2}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 120a4ccfd93c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoBranchrider
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

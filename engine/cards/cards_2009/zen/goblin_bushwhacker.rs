// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Bushwhacker {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! When this creature enters, if it was kicked, creatures you control get +1/+0 and gain haste
//! until end of turn.
// End of the generated card header.
// Provisional (unread 9f5390f6569f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBushwhacker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

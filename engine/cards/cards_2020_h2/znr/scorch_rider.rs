// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorch Rider {3}{R}
//! Creature — Human Warrior, 4/3
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! When this creature enters, if it was kicked, it gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 3aa90add91a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchRider
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

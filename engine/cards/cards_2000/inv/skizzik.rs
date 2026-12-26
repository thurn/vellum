// Generated from the card store by `just card header`: notes go below the end marker.
//! Skizzik {3}{R}
//! Creature — Elemental, 5/3
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Trample, haste
//! At the beginning of the end step, if this creature wasn't kicked, sacrifice it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skizzik
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Not(&Condition::Paid(CastingKind::Kicker)))
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

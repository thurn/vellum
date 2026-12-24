// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidpouncer {1}{R}
//! Creature — Eldrazi, 3/1
//!
//! Devoid (This card has no color.)
//! Kicker {2}{C} (You may pay an additional {2}{C} as you cast this spell.)
//! If this creature was kicked, it enters with two +1/+1 counters and a trample counter on it and
//! with haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KICKED: Condition = Condition::Paid(CastingKind::Kicker);

pub static CARD: CardDef = Printed::Voidpouncer
    .keywords(Keywords::DEVOID)
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{C}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&KICKED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Trample,
            &Amount::Fixed(1),
        ))
        .only_if(&KICKED)
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(KICKED),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        })
        .in_paragraph_before(),
    ])
    .card();

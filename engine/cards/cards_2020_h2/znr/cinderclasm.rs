// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderclasm {1}{R}
//! Instant
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Cinderclasm deals 1 damage to each creature. If it was kicked, it deals 2 damage to each
//! creature instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Recipients = Recipients::Permanents(permanents(creature()));

pub static CARD: CardDef = Printed::Cinderclasm
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &Effect::DealDamage {
            to: CREATURES,
            amount: Amount::Fixed(2),
        },
        &Effect::DealDamage {
            to: CREATURES,
            amount: Amount::Fixed(1),
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

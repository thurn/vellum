// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Skeleton {B}
//! Creature — Skeleton, 0/1
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! {B}: Regenerate this creature.
//! If this creature was kicked, it enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread bb887c8e9deb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgSkeleton
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

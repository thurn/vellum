// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Druid {2}{G}
//! Creature — Centaur Druid, 2/3
//!
//! Kicker {4}{G} (You may pay an additional {4}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, you gain 10 life.
// End of the generated card header.
// Provisional (unread 5b856838d4aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanDruid
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&gain_life(you(), 10))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

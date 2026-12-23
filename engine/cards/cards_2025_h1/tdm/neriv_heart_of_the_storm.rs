// Generated from the card store by `just card header`: notes go below the end marker.
//! Neriv, Heart of the Storm {1}{R}{W}{B}
//! Legendary Creature — Spirit Dragon, 4/5
//!
//! Flying
//! If a creature you control that entered this turn would deal damage, it deals twice that much
//! damage instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NerivHeartOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: Filter::All(&[creature(), yours(), Filter::EnteredThisTurn]),
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();

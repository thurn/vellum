// Generated from the card store by `just card header`: notes go below the end marker.
//! Surtr, Fiery Jötun {3}{R}{R}
//! Legendary Creature — Giant God Warrior, 5/5
//!
//! Trample (This creature can deal excess combat damage to the player it's attacking.)
//! Whenever you cast a historic spell, Surtr deals 3 damage to any target. (Artifacts, legendaries,
//! and Sagas are historic.)
// End of the generated card header.
// Provisional (unread db95b3ef65c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurtrFieryJotun
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();

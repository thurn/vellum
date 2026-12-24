// Generated from the card store by `just card header`: notes go below the end marker.
//! Suture Spirit {1}{W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! {W/B}{W/B}{W/B}: Regenerate target creature.
// End of the generated card header.
// Provisional (unread b3d56d66275f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SutureSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{W/B}{W/B}{W/B}")))
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])
    .card();

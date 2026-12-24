// Generated from the card store by `just card header`: notes go below the end marker.
//! Keiga, the Tide Star {5}{U}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Keiga dies, gain control of target creature.
// End of the generated card header.
// Provisional (unread 64d73cfc473a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeigaTheTideStar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();

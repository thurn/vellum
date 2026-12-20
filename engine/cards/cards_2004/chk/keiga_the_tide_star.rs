// Generated from the card store by `just card header`: notes go below the end marker.
//! Keiga, the Tide Star {5}{U}
//! Legendary Creature — Dragon Spirit, 5/5
//!
//! Flying
//! When Keiga dies, gain control of target creature.
// End of the generated card header.
// Phase draft 64d73cfc473a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

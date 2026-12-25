// Generated from the card store by `just card header`: notes go below the end marker.
//! Sneaky Snacker {U}{B}
//! Creature — Faerie Rogue, 2/1
//!
//! Flying
//! When you draw your third card in a turn, return this card from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SneakySnacker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::draws_nth(Players::You, 3))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();

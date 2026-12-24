// Generated from the card store by `just card header`: notes go below the end marker.
//! Birds of Paradise {G}
//! Creature — Bird, 0/1
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 430a7e55b0a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BirdsOfParadise
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

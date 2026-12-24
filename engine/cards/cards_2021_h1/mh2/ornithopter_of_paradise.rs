// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornithopter of Paradise {2}
//! Artifact Creature — Thopter, 0/2
//!
//! Flying
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 1f498165cc6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrnithopterOfParadise
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

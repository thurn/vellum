// Generated from the card store by `just card header`: notes go below the end marker.
//! Oasis Gardener {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! When this creature enters, you gain 2 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 645bf87a6a79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OasisGardener
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

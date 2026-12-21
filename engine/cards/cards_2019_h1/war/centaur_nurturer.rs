// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Nurturer {3}{G}
//! Creature — Centaur Druid, 2/4
//!
//! When this creature enters, you gain 3 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 7fc5a5251fb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurNurturer
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Envoy {2}{G}
//! Creature — Elf Scout, 3/2
//!
//! {1}{G}: Add one mana of any color.
// End of the generated card header.
// Phase draft 03ce3abe0c57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarEnvoy
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}{G}")),
        ManaSet::any_color(1),
    )])
    .card();

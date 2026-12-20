// Generated from the card store by `just card header`: notes go below the end marker.
//! Numai Outcast {3}{B}
//! Creature — Human Samurai, 1/1
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! {B}, Pay 5 life: Regenerate this creature.
// End of the generated card header.
// Phase draft 51a7783a5866: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NumaiOutcast
    .abilities(&[
        Ability::bushido(2),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(5)])).effect(&regenerate(this())),
    ])
    .card();

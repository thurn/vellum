// Generated from the card store by `just card header`: notes go below the end marker.
//! Skitter Eel {3}{U}
//! Creature — Fish Crab, 3/3
//!
//! {2}{U}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// End of the generated card header.
// Phase draft ad1f6484eb34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitterEel
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Adapt(2))])
    .card();

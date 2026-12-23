// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Stromgald {R}
//! Creature — Human Knight, 1/1
//!
//! {R}: Add {B}.
// End of the generated card header.
// Phase draft d2e52f6b32ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfStromgald
    .abilities(&[Ability::mana(
        Cost::mana(mana("{R}")),
        ManaSet::one(ManaColor::Black),
    )])
    .card();

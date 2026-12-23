// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Initiate {1}{B}
//! Creature — Human Wizard, 1/1
//!
//! {1}: Add {B}.
// End of the generated card header.
// Phase draft 77ef690ce82d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogInitiate
    .abilities(&[Ability::mana(
        Cost::mana(mana("{1}")),
        ManaSet::one(ManaColor::Black),
    )])
    .card();

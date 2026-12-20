// Generated from the card store by `just card header`: notes go below the end marker.
//! Project Deathlok Soldier {B}
//! Artifact Creature — Zombie Soldier, 1/2
//!
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft fc41c6d4287d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProjectDeathlokSoldier
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Creeper {1}{B}{G}
//! Creature — Elemental, 3/3
//!
//! {3}{B}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft c77f460f9f72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleCreeper
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}{G}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Durable Coilbug {1}{B}
//! Creature — Insect, 2/2
//!
//! {4}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft ebebb7b6510c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DurableCoilbug
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

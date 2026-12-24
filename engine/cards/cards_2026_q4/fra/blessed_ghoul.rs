// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Ghoul {W/B}
//! Creature — Zombie Cleric, 1/1
//!
//! Lifelink
//! {2}{W/B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 896cad100b73: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedGhoul
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::mana(mana("{W/B}{2}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

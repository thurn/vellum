// Generated from the card store by `just card header`: notes go below the end marker.
//! Project Deathlok Soldier {B}
//! Artifact Creature — Zombie Soldier, 1/2
//!
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread fc41c6d4287d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProjectDeathlokSoldier
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

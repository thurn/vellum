// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Ghoul {W/B}
//! Creature — Zombie Cleric, 1/1
//!
//! Lifelink
//! {2}{W/B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 896cad100b73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedGhoul
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::mana(mana("{W/B}{2}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

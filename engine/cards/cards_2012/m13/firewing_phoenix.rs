// Generated from the card store by `just card header`: notes go below the end marker.
//! Firewing Phoenix {3}{R}
//! Creature — Phoenix, 4/2
//!
//! Flying
//! {1}{R}{R}{R}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 5ea0c525c43f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirewingPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}{R}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

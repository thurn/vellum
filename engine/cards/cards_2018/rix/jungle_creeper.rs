// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Creeper {1}{B}{G}
//! Creature — Elemental, 3/3
//!
//! {3}{B}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread c77f460f9f72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleCreeper
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}{G}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

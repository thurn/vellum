// Generated from the card store by `just card header`: notes go below the end marker.
//! Durable Coilbug {1}{B}
//! Creature — Insect, 2/2
//!
//! {4}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread ebebb7b6510c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DurableCoilbug
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinking Spirit {3}{W}
//! Creature — Spirit, 2/2
//!
//! {0}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread f0c1e2da6898, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkingSpirit
    .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE)).effect(&return_to_hand(this()))])
    .card();

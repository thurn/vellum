// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnotic Grifter {U}
//! Creature — Human Rogue, 1/2
//!
//! {3}: This creature connives. (Draw a card, then discard a card. If you discarded a nonland card,
//! put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread fb638c9de8d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HypnoticGrifter
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&connives(this()))])
    .card();

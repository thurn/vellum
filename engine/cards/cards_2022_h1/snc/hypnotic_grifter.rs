// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnotic Grifter {U}
//! Creature — Human Rogue, 1/2
//!
//! {3}: This creature connives. (Draw a card, then discard a card. If you discarded a nonland card,
//! put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft fb638c9de8d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HypnoticGrifter
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&connives(this()))])
    .card();

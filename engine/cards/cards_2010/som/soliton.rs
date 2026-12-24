// Generated from the card store by `just card header`: notes go below the end marker.
//! Soliton {5}
//! Artifact Creature — Construct, 3/4
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Provisional (unread ecc66ce60668, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soliton
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();

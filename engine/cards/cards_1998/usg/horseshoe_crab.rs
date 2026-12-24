// Generated from the card store by `just card header`: notes go below the end marker.
//! Horseshoe Crab {2}{U}
//! Creature — Crab, 1/3
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Provisional (unread e41cdfa445b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorseshoeCrab
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();

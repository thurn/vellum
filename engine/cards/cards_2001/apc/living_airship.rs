// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Airship {3}{U}
//! Creature — Metathran, 2/3
//!
//! Flying
//! {2}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread d6f4f879f19e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingAirship
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this()))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigilant Drake {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! {2}{U}: Untap this creature.
// End of the generated card header.
// Provisional (unread 63c4cb784a6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigilantDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(this()))])
    .card();

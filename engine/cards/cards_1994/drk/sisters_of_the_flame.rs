// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisters of the Flame {1}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 305451be23d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SistersOfTheFlame
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();

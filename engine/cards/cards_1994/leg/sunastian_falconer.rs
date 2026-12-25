// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunastian Falconer {3}{R}{G}
//! Legendary Creature — Human Shaman, 4/4
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread fc1b3736a34c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunastianFalconer
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();

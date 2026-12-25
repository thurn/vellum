// Generated from the card store by `just card header`: notes go below the end marker.
//! Weaver of Currents {1}{G}{U}
//! Creature — Snake Druid, 2/2
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread e01b03c2a1ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaverOfCurrents
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();

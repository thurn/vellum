// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Tribe {G}{G}{G}
//! Creature — Elf Druid, 3/3
//!
//! {T}: Add {G}{G}{G}.
// End of the generated card header.
// Provisional (unread 316fffd11770, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarTribe
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 3))])
    .card();

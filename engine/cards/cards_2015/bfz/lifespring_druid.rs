// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifespring Druid {2}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 0e54f0103228, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifespringDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

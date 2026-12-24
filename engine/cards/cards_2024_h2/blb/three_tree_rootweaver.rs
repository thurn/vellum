// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tree Rootweaver {1}{G}
//! Creature — Mole Druid, 1/3
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 9cc8efe55c6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeTreeRootweaver
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Forest Druid {1}{G}
//! Creature — Treefolk Druid, 0/4
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread c4fbe530ce12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatForestDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

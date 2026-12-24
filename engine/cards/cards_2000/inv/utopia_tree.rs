// Generated from the card store by `just card header`: notes go below the end marker.
//! Utopia Tree {1}{G}
//! Creature — Plant, 0/2
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread e26901f718cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtopiaTree
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

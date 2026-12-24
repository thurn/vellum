// Generated from the card store by `just card header`: notes go below the end marker.
//! Goobbue Gardener {1}{G}
//! Creature — Plant Beast, 1/3
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread f32ac722f076, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoobbueGardener
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Opaline Unicorn {3}
//! Artifact Creature — Unicorn, 1/2
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 7e8cdb6ced3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalineUnicorn
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

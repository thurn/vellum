// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Ingot {3}
//! Artifact
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 51bad9a3c21a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelIngot
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

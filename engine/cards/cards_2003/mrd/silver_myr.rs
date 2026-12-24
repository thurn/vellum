// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread b9c7b3968254, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();

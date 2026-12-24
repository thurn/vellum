// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaden Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread 3b6d80c61a53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadenMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();

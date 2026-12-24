// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread f9241f3739be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

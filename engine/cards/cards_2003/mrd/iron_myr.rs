// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 919765fbf5f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();

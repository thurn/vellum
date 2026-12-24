// Generated from the card store by `just card header`: notes go below the end marker.
//! Palladium Myr {3}
//! Artifact Creature — Myr, 2/2
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread d1b4669aca69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalladiumMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();

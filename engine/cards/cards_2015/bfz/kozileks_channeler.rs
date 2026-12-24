// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Channeler {5}
//! Creature — Eldrazi, 4/4
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread 4df972564001, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksChanneler
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();

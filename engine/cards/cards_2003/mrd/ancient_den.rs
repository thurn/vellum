// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Den
//! Artifact Land
//!
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread bbfc93a9c946, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientDen
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();

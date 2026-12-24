// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Pilgrim {G}
//! Creature — Human Monk, 1/1
//!
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread c3a6dd0043c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynsPilgrim
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();

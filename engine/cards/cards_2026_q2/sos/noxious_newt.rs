// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Newt {1}{G}
//! Creature — Salamander, 1/2
//!
//! Deathtouch
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread e4fd832082ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousNewt
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

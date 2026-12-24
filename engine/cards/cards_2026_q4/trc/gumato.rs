// Generated from the card store by `just card header`: notes go below the end marker.
//! Gumato {4}{G}
//! Creature — Ape Beast, 4/5
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {T}: Add {G}{G}{G}.
// End of the generated card header.
// Provisional (unread eecf3b9a6dbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gumato
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 3))])
    .card();

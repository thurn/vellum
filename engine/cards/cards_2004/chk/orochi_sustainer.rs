// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Sustainer {1}{G}
//! Creature — Snake Shaman, 1/2
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 4725c8e31150, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiSustainer
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

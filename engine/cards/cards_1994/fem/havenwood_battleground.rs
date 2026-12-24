// Generated from the card store by `just card header`: notes go below the end marker.
//! Havenwood Battleground
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {T}, Sacrifice this land: Add {G}{G}.
// End of the generated card header.
// Provisional (unread f315e369c00d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavenwoodBattleground
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Green, 2)),
    ])
    .card();

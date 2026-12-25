// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Dryad {1}{G}
//! Creature — Dryad, 1/2
//!
//! Deathtouch
//! {T}: Add {C}.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightshadeDryad
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

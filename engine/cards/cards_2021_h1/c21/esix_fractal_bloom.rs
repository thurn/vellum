// Generated from the card store by `just card header`: notes go below the end marker.
//! Esix, Fractal Bloom {4}{G}{U}
//! Legendary Creature — Fractal, 4/4
//!
//! Flying
//! The first time you would create one or more tokens during each of your turns, you may instead
//! choose a creature other than Esix and create that many tokens that are copies of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsixFractalBloom
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::first_tokens_as_chosen_copies(&creature()),
    )])
    .card();

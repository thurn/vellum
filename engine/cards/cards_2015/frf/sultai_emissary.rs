// Generated from the card store by `just card header`: notes go below the end marker.
//! Sultai Emissary {1}{B}
//! Creature — Zombie Warrior, 1/1
//!
//! When this creature dies, manifest the top card of your library. (Put that card onto the
//! battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a
//! creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SultaiEmissary
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&Effect::manifest_top(&Players::You, 1))],
    )
    .card();

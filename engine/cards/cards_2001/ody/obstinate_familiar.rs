// Generated from the card store by `just card header`: notes go below the end marker.
//! Obstinate Familiar {R}
//! Creature — Lizard, 1/1
//!
//! If you would draw a card, you may skip that draw instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObstinateFamiliar
    .abilities(&[
        Ability::replacing(&Replacement::may_replace_draws(Players::You)).effect(&sequence(&[])),
    ])
    .card();

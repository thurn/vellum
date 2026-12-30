// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchful Radstag {2}{G}
//! Creature — Elk Mutant, 2/2
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever this creature evolves, create a token that's a copy of it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatchfulRadstag
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(&Trigger::EVOLVES).effect(&create_copy(you(), this())),
    ])
    .card();

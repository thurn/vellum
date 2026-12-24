// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Moonvessel {1}
//! Artifact Creature — Myr, 1/1
//!
//! When this creature dies, add {C}.
// End of the generated card header.
// Provisional (unread 81ed9e000a2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrMoonvessel
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(1),
        ))],
    )
    .card();

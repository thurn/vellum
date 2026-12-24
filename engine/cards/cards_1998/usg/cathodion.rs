// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathodion {3}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, add {C}{C}{C}.
// End of the generated card header.
// Provisional (unread 622b2e9a72d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cathodion
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(3),
        ))],
    )
    .card();

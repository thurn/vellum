// Generated from the card store by `just card header`: notes go below the end marker.
//! Su-Chi {4}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature dies, add {C}{C}{C}{C}.
// End of the generated card header.
// Provisional (unread 8901d20e54d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuChi
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&add_mana_of_kind(
            you(),
            ManaColor::Colorless,
            Amount::Fixed(4),
        ))],
    )
    .card();

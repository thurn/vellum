// Generated from the card store by `just card header`: notes go below the end marker.
//! Su-Chi {4}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature dies, add {C}{C}{C}{C}.
// End of the generated card header.
// Phase draft 8901d20e54d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

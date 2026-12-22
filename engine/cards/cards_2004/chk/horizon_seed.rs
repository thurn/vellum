// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Seed {4}{W}
//! Creature — Spirit, 2/1
//!
//! Whenever you cast a Spirit or Arcane spell, regenerate target creature.
// End of the generated card header.
// Phase draft 20b72f45ba43: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonSeed
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();

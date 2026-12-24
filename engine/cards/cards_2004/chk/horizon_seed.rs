// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Seed {4}{W}
//! Creature — Spirit, 2/1
//!
//! Whenever you cast a Spirit or Arcane spell, regenerate target creature.
// End of the generated card header.
// Provisional (unread 20b72f45ba43, rulings, ui): `just set debt` says what is left to settle.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Nosy Goblin {2}{R}
//! Creature — Goblin, 2/1
//!
//! {T}, Sacrifice this creature: Destroy target face-down creature.
// End of the generated card header.
// Provisional (unread 5d58acaf9e1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NosyGoblin
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::FaceDown]),
        ))
        .effect(&destroy(target()))])
    .card();

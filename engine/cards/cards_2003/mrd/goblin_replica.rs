// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Replica {3}
//! Artifact Creature — Goblin, 2/2
//!
//! {3}{R}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Provisional (unread e685e7a887d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();

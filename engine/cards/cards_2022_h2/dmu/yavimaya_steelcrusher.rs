// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Steelcrusher {1}{R}
//! Creature — Ape Warrior, 2/2
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! {1}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Phase draft 6cc4e4561308: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaSteelcrusher
    .abilities(&[
        Ability::enlist(),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Bloodstock {4}{B}
//! Creature — Phyrexian Zombie, 3/3
//!
//! When this creature leaves the battlefield, destroy target white creature. It can't be
//! regenerated.
// End of the generated card header.
// Phase draft 82efa077825d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianBloodstock
    .abilities(&[Ability::triggered(&Trigger::LEAVES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();

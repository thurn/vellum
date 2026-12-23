// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Skysweeper {G}
//! Creature — Elf Warrior, 1/1
//!
//! {4}{G}, Sacrifice a creature: Destroy target creature with flying.
// End of the generated card header.
// Phase draft 6ee0cdb3d54e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishSkysweeper
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}{G}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();

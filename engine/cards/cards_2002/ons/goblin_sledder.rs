// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Sledder {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice a Goblin: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft fe34e15a8c36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSledder
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Goblin,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

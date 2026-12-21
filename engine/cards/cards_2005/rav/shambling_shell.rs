// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Shell {1}{B}{G}
//! Creature — Plant Zombie, 3/1
//!
//! Sacrifice this creature: Put a +1/+1 counter on target creature.
//! Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this
//! card from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 64114cfada12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingShell
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::dredge(3)),
    ])
    .card();

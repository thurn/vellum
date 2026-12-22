// Generated from the card store by `just card header`: notes go below the end marker.
//! Suncrusher {9}
//! Artifact Creature — Construct, 3/3
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! {4}, {T}, Remove a +1/+1 counter from this creature: Destroy target creature.
//! {2}, Remove a +1/+1 counter from this creature: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 4a0fa36ee6cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Suncrusher
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&destroy(target())),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&return_to_hand(this())),
    ])
    .card();

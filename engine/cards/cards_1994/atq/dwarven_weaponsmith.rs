// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Weaponsmith {1}{R}
//! Creature — Dwarf Artificer, 1/1
//!
//! {T}, Sacrifice an artifact: Put a +1/+1 counter on target creature. Activate only during your
//! upkeep.
// End of the generated card header.
// Phase draft 8f54d90ce6ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenWeaponsmith
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Step(TurnStep::Upkeep),
    })
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

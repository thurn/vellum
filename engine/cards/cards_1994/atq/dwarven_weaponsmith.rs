// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Weaponsmith {1}{R}
//! Creature — Dwarf Artificer, 1/1
//!
//! {T}, Sacrifice an artifact: Put a +1/+1 counter on target creature. Activate only during your
//! upkeep.
// End of the generated card header.
// Provisional (unread 8f54d90ce6ac, rulings, ui): `just set debt` says what is left to settle.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Armorer {R}
//! Creature — Dwarf, 0/2
//!
//! {R}, {T}, Discard a card: Put a +0/+1 counter or a +1/+0 counter on target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenArmorer
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counter_of_choice(
        target(),
        &[CounterKind::PlusZeroPlusOne, CounterKind::PlusOnePlusZero],
    ))])
    .card();

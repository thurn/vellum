// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Discharge {X}{R}
//! Instant
//!
//! Flame Discharge deals X damage to target creature or planeswalker. If you controlled a modified
//! creature as you cast this spell, it deals X plus 2 damage instead. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MODIFIED: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Modified,
        creature(),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FlameDischarge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &Condition::AsCast(&MODIFIED),
                then: &Amount::Plus(2, &Amount::X),
                otherwise: &Amount::X,
            },
        })])
    .card();

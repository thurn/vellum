// Generated from the card store by `just card header`: notes go below the end marker.
//! Trap Digger {3}{W}
//! Creature — Human Soldier, 1/3
//!
//! {2}{W}, {T}: Put a trap counter on target land you control.
//! Sacrifice a land with a trap counter on it: This creature deals 3 damage to target attacking
//! creature without flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapDigger
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::Trap, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::LAND),
            with_counter(CounterKind::Trap),
        ]))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        }),
    ])
    .card();

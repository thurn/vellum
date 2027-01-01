// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornmantle Striker {4}{B}
//! Creature — Elf Rogue, 4/3
//!
//! When this creature enters, choose one —
//! • Remove X counters from target permanent, where X is the number of Elves you control.
//! • Target creature an opponent controls gets -X/-X until end of turn, where X is the number of
//! Elves you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELVES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Elf),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::ThornmantleStriker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::Counters(CounterEffect::RemoveCounters {
                    objects: target(),
                    kind: None,
                    count: ELVES,
                    up_to: false,
                }),
                &[TargetSpec::permanent(Filter::Any)],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::minus_pt_by(&ELVES, &ELVES)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))],
            ),
        ]))])
    .card();

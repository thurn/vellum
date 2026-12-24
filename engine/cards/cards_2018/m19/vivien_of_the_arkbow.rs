// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien of the Arkbow {4}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 5
//!
//! +2: Put two +1/+1 counters on up to one target creature.
//! −3: Target creature you control deals damage equal to its power to target creature you don't
//! control.
//! −9: Creatures you control get +4/+4 and gain trample until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivienOfTheArkbow
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::loyalty(-3))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
        Ability::activated(Cost::loyalty(-9)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

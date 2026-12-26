// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Retribution {2}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Creatures you control get +1/+0 until end of turn.
//! • Target Vampire you control deals damage equal to its power to another target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovRetribution
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    permanents(creature_you_control()),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &damage_from(
                    target(),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(target()),
                ),
                &[
                    TargetSpec::permanent(Filter::All(&[
                        Filter::Subtype(Subtype::Vampire),
                        Filter::Whose(&Players::You),
                    ])),
                    TargetSpec::creature().distinct(),
                ],
            ),
        ],
    ))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm the Seedcore {2}{G}{G}
//! Sorcery
//!
//! Distribute four +1/+1 counters among up to four target creatures you control. Creatures you
//! control gain vigilance and trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormTheSeedcore
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(0, 4),
        )
        .effect(&sequence(&[
            distribute_counters(CounterKind::PlusOne, 4),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE.union(Keywords::TRAMPLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

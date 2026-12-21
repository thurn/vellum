// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of the Coalition {G}
//! Instant
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Target creature you control gets +2/+2 until end of turn. If this spell was kicked, put a +1/+1
//! counter on each creature you control.
// End of the generated card header.
// Phase draft ca42e4533fec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfTheCoalition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Galuf's Final Act {1}{G}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains "When this creature dies, put a number
//! of +1/+1 counters equal to its power on up to one target creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The granted "When this creature dies, put a number of +1/+1 counters equal to its power on up
/// to one target creature."
const PASSES_ON: Ability = Ability::triggered(&Trigger::DIES)
    .target(&TargetSpec::up_to(
        1,
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&Effect::AddCounters {
        objects: target(),
        kind: CounterKind::PlusOne,
        count: Amount::Power(Objects::This),
    });

pub static CARD: CardDef = Printed::GalufsFinalAct
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[PASSES_ON])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

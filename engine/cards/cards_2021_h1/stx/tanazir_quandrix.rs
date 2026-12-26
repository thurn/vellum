// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanazir Quandrix {3}{G}{U}
//! Legendary Creature — Elder Dragon, 4/4
//!
//! Flying, trample
//! When Tanazir Quandrix enters, double the number of +1/+1 counters on target creature you
//! control.
//! Whenever Tanazir Quandrix attacks, you may have the base power and toughness of other creatures
//! you control become equal to Tanazir Quandrix's power and toughness until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TanazirQuandrix
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&double_counters(target(), CounterKind::PlusOne)),
        whenever_attacks(&may(
            you(),
            &modify(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &[Modification::SetBasePt(
                    &Amount::Power(Objects::This),
                    &Amount::Toughness(Objects::This),
                )],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

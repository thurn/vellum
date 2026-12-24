// Generated from the card store by `just card header`: notes go below the end marker.
//! Zimone, Paradox Sculptor {2}{G}{U}
//! Legendary Creature — Human Wizard, 1/4
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on each of up to two target
//! creatures you control.
//! {G}{U}, {T}: Double the number of each kind of counter on up to two target creatures and/or
//! artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZimoneParadoxSculptor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[creature(), Filter::Types(Types::ARTIFACT)]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

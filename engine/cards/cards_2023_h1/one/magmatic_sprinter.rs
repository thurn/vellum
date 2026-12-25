// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Sprinter {2}{R}
//! Creature — Phyrexian Warrior, 3/2
//!
//! Haste
//! When this creature enters, put two oil counters on target artifact or creature you control.
//! At the beginning of your end step, return this creature to its owner's hand unless you remove
//! two oil counters from it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaticSprinter
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Oil, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&unless(
            &return_to_hand(this()),
            Players::You,
            Cost::part(&CostPart::remove_n(CounterKind::Oil, 2)),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

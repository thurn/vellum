// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspirit, Flagship Vessel {U}{R}{W}
//! Legendary Artifact — Spacecraft, 5/5
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 1+ | At the beginning of combat on your turn, put your choice of a +1/+1 counter or two charge
//! counters on up to one other target artifact.
//! 8+ | Flying
//! Other artifacts you control have hexproof and indestructible.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiritFlagshipVessel
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<1>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .other(),
            )
            .effect(&add_counters_of_choice(
                target(),
                &[(CounterKind::PlusOne, 1), (CounterKind::Charge, 2)],
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgehacker Mech {4}
//! Artifact — Vehicle, 5/5
//!
//! Menace
//! When this Vehicle enters, it deals damage equal to twice the number of Vehicles you control to
//! target creature or planeswalker an opponent controls.
//! Crew 4
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgehackerMech
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            }),
        Ability::crew(4),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

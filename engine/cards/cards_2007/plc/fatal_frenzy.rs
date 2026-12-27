// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Frenzy {2}{R}
//! Instant
//!
//! Until end of turn, target creature you control gains trample and gets +X/+0, where X is its
//! power. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FatalFrenzy
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddKeywords(Keywords::TRAMPLE),
                        Modification::pt_by(
                            &Amount::Power(Objects::Target(SpecIx::new(0))),
                            &Amount::Fixed(0),
                            PtSigns::Plus,
                        ),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

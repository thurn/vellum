// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Victory {4}{R}
//! Instant — Lesson
//!
//! Overwhelming Victory deals 5 damage to target creature. Each creature you control gains trample
//! and gets +X/+0 until end of turn, where X is the amount of excess damage dealt this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingVictory
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::ExcessDamage(target()),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

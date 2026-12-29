// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsagan, Raider Warlord {R}{W}{B}
//! Legendary Creature — Dinosaur Berserker, 1/4
//!
//! Double strike
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Whenever Tsagan attacks, creatures you control get +1/+0 until end of turn for each creature you
//! control with first strike or double strike.
//! Max speed — Tsagan has deathtouch and other creatures you control have first strike.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TsaganRaiderWarlord
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::start_your_engines(),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::AnyOf(&[
                        Filter::Keywords(Keywords::FIRST_STRIKE),
                        Filter::Keywords(Keywords::DOUBLE_STRIKE),
                    ]),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        })),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }))
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

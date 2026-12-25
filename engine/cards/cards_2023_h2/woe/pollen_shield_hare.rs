// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollen-Shield Hare {1}{W}
//! Creature — Rabbit, 2/2
//!
//! Creature tokens you control get +1/+1.
//!
//! Hare Raising {G}
//! Sorcery — Adventure
//!
//! Target creature you control gains vigilance and gets +X/+X until end of turn, where X is the
//! number of creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PollenShieldHare,
    PrintedShape::PollenShieldHare,
    &[
        Printed::PollenShieldHare.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })]),
        Printed::HareRaising.abilities(&[Ability::spell()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::pt_by(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

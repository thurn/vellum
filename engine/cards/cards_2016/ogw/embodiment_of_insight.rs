// Generated from the card store by `just card header`: notes go below the end marker.
//! Embodiment of Insight {4}{G}
//! Creature — Elemental, 4/4
//!
//! Vigilance
//! Land creatures you control have vigilance.
//! Landfall — Whenever a land you control enters, you may have target land you control become a 3/3
//! Elemental creature with haste until end of turn. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EmbodimentOfInsight
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

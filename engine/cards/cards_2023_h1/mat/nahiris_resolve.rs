// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Resolve {3}{R}{W}
//! Enchantment
//!
//! Creatures you control get +1/+0 and have haste.
//! At the beginning of your end step, exile any number of nontoken artifacts and/or creatures you
//! control. Return those cards to the battlefield under their owner's control at the beginning of
//! your next upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NahirisResolve
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            choose_any_number(
                you(),
                permanents(Filter::All(&[
                    Filter::Not(&Filter::Token),
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::You),
                ])),
                Prompt::new(Purpose::Choose),
            ),
            exile(those()),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

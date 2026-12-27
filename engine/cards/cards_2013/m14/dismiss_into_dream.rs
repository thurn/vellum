// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismiss into Dream {6}{U}
//! Enchantment
//!
//! Each creature your opponents control is an Illusion in addition to its other types and has "When
//! this creature becomes the target of a spell or ability, sacrifice it."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismissIntoDream
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        condition: None,
        modifications: &[
            Modification::AddSubtype(Subtype::Illusion),
            Modification::grant(0),
        ],
    })])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

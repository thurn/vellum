// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Stagecoach {3}{R}
//! Artifact — Vehicle, */5
//!
//! Smoldering Stagecoach's power is equal to the number of instant and sorcery cards in your
//! graveyard.
//! Whenever this Vehicle attacks, the next instant spell and the next sorcery spell you cast this
//! turn each have cascade.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingStagecoach
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )))],
        }),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCascade(Filter::Types(Types::INSTANT)),
            )),
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCascade(Filter::Types(Types::SORCERY)),
            )),
        ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

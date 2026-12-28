// Generated from the card store by `just card header`: notes go below the end marker.
//! Pristine Angel {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! As long as this creature is untapped, it has protection from artifacts and from each color.
//! Whenever you cast a spell, you may untap this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PristineAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[
                Modification::AddProtection(Protection::From(&Filter::Types(Types::ARTIFACT))),
                Modification::AddProtection(Protection::Colors(Colors::ALL)),
            ],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

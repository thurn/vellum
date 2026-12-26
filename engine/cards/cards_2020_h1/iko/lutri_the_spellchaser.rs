// Generated from the card store by `just card header`: notes go below the end marker.
//! Lutri, the Spellchaser {1}{U/R}{U/R}
//! Legendary Creature — Elemental Otter, 3/2
//!
//! Companion — Each nonland card in your starting deck has a different name. (If this card is your
//! chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
//! Flash
//! When Lutri enters, if you cast it, copy target instant or sorcery spell you control. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LutriTheSpellchaser
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::companion_rule(&DeckRule::UniqueNames(Filter::Not(&Filter::Types(
            Types::LAND,
        )))),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

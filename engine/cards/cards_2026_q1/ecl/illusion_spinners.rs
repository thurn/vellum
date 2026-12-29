// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusion Spinners {4}{U}
//! Creature — Faerie Wizard, 4/3
//!
//! You may cast this spell as though it had flash if you control a Faerie.
//! Flying
//! This creature has hexproof as long as it's untapped. (It can't be the target of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionSpinners
    .flash_if(&exists(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Faerie),
        Filter::Whose(&Players::You),
    ]))))
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

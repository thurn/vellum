// Generated from the card store by `just card header`: notes go below the end marker.
//! Tishana's Tidebinder {2}{U}
//! Creature — Merfolk Wizard, 3/2
//!
//! Flash
//! When this creature enters, counter up to one target activated or triggered ability. If an
//! ability of an artifact, creature, or planeswalker is countered this way, that permanent loses
//! all abilities for as long as this creature remains on the battlefield. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TishanasTidebinder
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Ability, Filter::Any))
        .effect(&sequence(&[
            counter(target()),
            modify(
                Objects::Matching(
                    &Objects::CounteredSources,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                ),
                &[Modification::LoseAllAbilities],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

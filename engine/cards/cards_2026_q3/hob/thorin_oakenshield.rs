// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorin Oakenshield {R}{W}
//! Legendary Creature — Dwarf Noble, 3/2
//!
//! Trample
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, artifacts and creatures you control have ward {1}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorinOakenshield
    .keywords(Keywords::STORIED.union(Keywords::TRAMPLE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::Holds(
            you(),
            vellum_card::PlayerDesignation::EnduringStory,
        )),
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();

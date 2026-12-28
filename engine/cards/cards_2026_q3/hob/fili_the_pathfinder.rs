// Generated from the card store by `just card header`: notes go below the end marker.
//! Fíli the Pathfinder {3}{W}
//! Legendary Creature — Dwarf Scout, 2/2
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, creatures you control get +1/+1.
//! Whenever Fíli or another nontoken Dwarf you control enters, create a 2/2 red Dwarf creature
//! token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fíli the Pathfinder
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dwarf),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static DWARF: CardDef = Token::DwarfToken.card();

pub static CARD: CardDef = Printed::FiliThePathfinder
    .keywords(Keywords::STORIED)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: Some(Condition::Holds(
                you(),
                vellum_card::PlayerDesignation::EnduringStory,
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &DWARF, 1)),
    ])
    .card()
    .creating(&[&DWARF]);

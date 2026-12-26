// Generated from the card store by `just card header`: notes go below the end marker.
//! Skemfar Avenger {1}{B}
//! Creature — Elf Berserker, 3/1
//!
//! Whenever another nontoken Elf or Berserker you control dies, you draw a card and you lose 1
//! life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ELF_OR_BERSERKER: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Subtype(Subtype::Berserker),
    ]),
    Filter::Not(&Filter::Token),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::SkemfarAvenger
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(ELF_OR_BERSERKER),
    ))
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();

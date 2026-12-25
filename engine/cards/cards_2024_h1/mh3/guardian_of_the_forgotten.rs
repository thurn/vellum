// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Forgotten {3}{W}
//! Creature — Elephant Warrior, 4/4
//!
//! Vigilance
//! Whenever a modified creature you control dies, manifest the top card of your library.
//! (Equipment, Auras you control, and counters are modifications. To manifest a card, put it onto
//! the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's
//! a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MODIFIED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Modified,
    ])),
);

pub static CARD: CardDef = Printed::GuardianOfTheForgotten
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&MODIFIED_CREATURE_DIES).effect(&Effect::manifest_top(&Players::You, 1))
    ])
    .card();

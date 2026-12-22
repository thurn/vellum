// Generated from the card store by `just card header`: notes go below the end marker.
//! Ganax, Astral Hunter {4}{R}
//! Legendary Creature — Dragon, 3/4
//!
//! Flying
//! Whenever Ganax or another Dragon you control enters, create a Treasure token. (It's an artifact
//! with "{T}, Sacrifice this token: Add one mana of any color.")
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Phase draft 5536d04e5f78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GanaxAstralHunter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card()
    .creating(&[&TREASURE]);

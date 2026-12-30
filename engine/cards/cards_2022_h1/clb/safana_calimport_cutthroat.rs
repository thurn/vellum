// Generated from the card store by `just card header`: notes go below the end marker.
//! Safana, Calimport Cutthroat {2}{B}
//! Legendary Creature — Human Rogue, 3/2
//!
//! Menace
//! At the beginning of your end step, if you have the initiative, create a Treasure token. Create
//! three of those tokens instead if you've completed a dungeon.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::PlayerDesignation;

pub static CARD: CardDef = Printed::SafanaCalimportCutthroat
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&if_else(
                Condition::CompletedDungeon(Players::You),
                &create_tokens(you(), &TREASURE, 3),
                &create_tokens(you(), &TREASURE, 1),
            )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card()
    .creating(&[&TREASURE]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Imoen, Mystic Trickster {2}{U}
//! Legendary Creature — Human Rogue Wizard, 2/3
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! At the beginning of your end step, if you have the initiative, draw a card. Draw another card if
//! you've completed a dungeon.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

pub static CARD: CardDef = Printed::ImoenMysticTrickster
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&sequence(&[
                draw(you(), 1),
                if_then(Condition::CompletedDungeon(Players::You), &draw(you(), 1)),
            ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();

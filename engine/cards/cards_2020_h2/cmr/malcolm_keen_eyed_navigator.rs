// Generated from the card store by `just card header`: notes go below the end marker.
//! Malcolm, Keen-Eyed Navigator {2}{U}
//! Legendary Creature — Siren Pirate, 2/2
//!
//! Flying
//! Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure
//! token for each opponent dealt damage. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::Dealing;

pub static CARD: CardDef = Printed::MalcolmKeenEyedNavigator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::sources_damage_players(
            Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Whose(&Players::You),
            ]),
            Players::EachOpponent,
            Dealing::Any,
        ))
        .effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::PlayersWho(Players::DamagedOpponents, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&TREASURE]);

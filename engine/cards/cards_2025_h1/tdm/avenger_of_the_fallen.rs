// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenger of the Fallen {2}{B}
//! Creature — Human Warrior, 2/4
//!
//! Deathtouch
//! Mobilize X, where X is the number of creature cards in your graveyard. (Whenever this creature
//! attacks, create X tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the
//! beginning of the next end step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

const CREATURE_CARDS: Amount = Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature()));

pub static CARD: CardDef = Printed::AvengerOfTheFallen
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            CREATURE_CARDS,
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
    ])
    .card()
    .creating(&[&WARRIOR]);

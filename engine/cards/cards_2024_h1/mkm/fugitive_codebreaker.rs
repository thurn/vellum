// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugitive Codebreaker {1}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! Prowess, haste
//! Disguise {5}{R}. This cost is reduced by {1} for each instant and sorcery card in your
//! graveyard. (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
//! When this creature is turned face up, discard your hand, then draw three cards.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FugitiveCodebreaker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                draw(you(), 3),
            ])),
    ])
    .casting(&[CastingOption::DisguiseReduced {
        cost: Cost::mana(mana("{5}{R}")),
        less: &Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            instant_or_sorcery(),
        )),
    }])
    .card();

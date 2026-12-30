// Generated from the card store by `just card header`: notes go below the end marker.
//! Knuckles the Echidna {2}{R}{R}
//! Legendary Creature — Echidna Warrior, 2/4
//!
//! Double strike, trample, haste
//! Whenever one or more creatures you control deal combat damage to a player, create a Treasure
//! token.
//! Treasure Hunter — At the beginning of your upkeep, if you control thirty or more artifacts, you
//! win the game.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::KnucklesTheEchidna
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(30),
            ))
            .effect(&win_game(you())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Treasure Hunter")])
    .card()
    .creating(&[&TREASURE]);

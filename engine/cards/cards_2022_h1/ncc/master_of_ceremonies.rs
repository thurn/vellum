// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Ceremonies {3}{W}
//! Creature — Rhino Druid, 3/4
//!
//! At the beginning of your upkeep, each opponent chooses money, friends, or secrets. For each
//! player who chose money, you and that player each create a Treasure token. For each player who
//! chose friends, you and that player each create a 1/1 green and white Citizen creature token. For
//! each player who chose secrets, you and that player each draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const MONEY: Players = Players::WithNumber(NumberRank::Chose(0));
const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(1));
const SECRETS: Players = Players::WithNumber(NumberRank::Chose(2));

// Token printings as made by: Master of Ceremonies
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::MasterOfCeremonies
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::collect_options(
                each_opponent(),
                each_opponent(),
                &["money", "friends", "secrets"],
                &[
                    for_each_player(
                        MONEY,
                        &create_tokens(Players::YouAndThatPlayer, &TREASURE, 1),
                    ),
                    for_each_player(
                        FRIENDS,
                        &create_tokens(Players::YouAndThatPlayer, &CITIZEN, 1),
                    ),
                    for_each_player(SECRETS, &draw(Players::YouAndThatPlayer, 1)),
                ],
            ),
        ),
    ])
    .card()
    .creating(&[&TREASURE, &CITIZEN]);

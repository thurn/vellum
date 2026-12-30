// Generated from the card store by `just card header`: notes go below the end marker.
//! Erestor of the Council {1}{G}{U}
//! Legendary Creature — Elf Noble, 2/4
//!
//! Whenever players finish voting, each opponent who voted for a choice you voted for creates a
//! Treasure token. You scry X, where X is the number of opponents who voted for a choice you didn't
//! vote for. Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ErestorOfTheCouncil
    .abilities(&[Ability::triggered(&Trigger::voting_finished())
        .effect(&sequence(&[
            create_tokens(Players::VotingWithYou(true), &TREASURE, 1),
            Effect::Scry {
                player: you(),
                count: Amount::PlayerCount(Players::VotingWithYou(false)),
            },
            draw(you(), 1),
        ]))
        .where_x()])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop])])
    .card()
    .creating(&[&TREASURE]);

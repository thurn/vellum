// Generated from the card store by `just card header`: notes go below the end marker.
//! Curiosity Crafter {3}{U}
//! Creature — Bird Wizard, 3/3
//!
//! Flying
//! You have no maximum hand size.
//! Whenever a creature token you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft 191a9b375907: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CuriosityCrafter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

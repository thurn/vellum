// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser's Journal {5}
//! Artifact — Book
//!
//! You have no maximum hand size.
//! At the beginning of your upkeep, you gain 1 life for each card in your hand.
// End of the generated card header.
// Phase draft f05b4123a340: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VensersJournal
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            },
        ),
    ])
    .card();

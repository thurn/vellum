// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Creation {1}{G}{U}{R}
//! Enchantment
//!
//! You may play an additional land on each of your turns.
//! Whenever you cast a spell, draw two cards.
//! At the beginning of your end step, discard your hand.
// End of the generated card header.
// Phase draft c74a893fd826: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongOfCreation
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&draw(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
    ])
    .card();

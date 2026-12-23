// Generated from the card store by `just card header`: notes go below the end marker.
//! Moderation {1}{W}{U}
//! Enchantment
//!
//! You can't cast more than one spell each turn.
//! Whenever you cast a spell, draw a card.
// End of the generated card header.
// Phase draft db4746de2aff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moderation
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&draw(you(), 1)),
    ])
    .card();

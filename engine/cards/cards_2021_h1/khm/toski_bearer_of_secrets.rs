// Generated from the card store by `just card header`: notes go below the end marker.
//! Toski, Bearer of Secrets {3}{G}
//! Legendary Creature — Squirrel, 1/1
//!
//! This spell can't be countered.
//! Indestructible
//! Toski attacks each combat if able.
//! Whenever a creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ToskiBearerOfSecrets
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

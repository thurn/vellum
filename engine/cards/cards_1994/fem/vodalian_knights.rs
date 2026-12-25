// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Knights {1}{U}{U}
//! Creature — Merfolk Knight, 2/2
//!
//! First strike
//! This creature can't attack unless defending player controls an Island.
//! When you control no Islands, sacrifice this creature.
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread ba463872c477, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianKnights
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

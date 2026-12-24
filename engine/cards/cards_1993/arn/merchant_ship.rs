// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant Ship {U}
//! Creature — Human, 0/2
//!
//! This creature can't attack unless defending player controls an Island.
//! Whenever this creature attacks and isn't blocked, you gain 2 life.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Phase draft 2ef5590b0011: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantShip
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

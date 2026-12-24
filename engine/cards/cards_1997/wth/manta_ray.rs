// Generated from the card store by `just card header`: notes go below the end marker.
//! Manta Ray {1}{U}{U}
//! Creature — Fish, 3/3
//!
//! This creature can't attack unless defending player controls an Island.
//! This creature can't be blocked except by blue creatures.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Phase draft 3751357a2c07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantaRay
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Colors(Colors::BLUE)),
        )),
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

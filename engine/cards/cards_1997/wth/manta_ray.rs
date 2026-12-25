// Generated from the card store by `just card header`: notes go below the end marker.
//! Manta Ray {1}{U}{U}
//! Creature — Fish, 3/3
//!
//! This creature can't attack unless defending player controls an Island.
//! This creature can't be blocked except by blue creatures.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 41b10f05aa6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantaRay
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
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

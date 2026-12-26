// Generated from the card store by `just card header`: notes go below the end marker.
//! Orgg {3}{R}{R}
//! Creature — Orgg, 6/6
//!
//! Trample
//! This creature can't attack if defending player controls an untapped creature with power 3 or
//! greater.
//! This creature can't block creatures with power 3 or greater.
// End of the generated card header.
// Provisional (unread 7d95ef5c6c1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Orgg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Tapped),
                    power_at_least(3),
                ]),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Not(&power_at_least(3)),
            },
            when: When::AsUsual,
        }),
    ])
    .card();

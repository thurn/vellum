// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Jailer {1}{R}
//! Creature — Goblin, 2/2
//!
//! This creature can't attack if defending player controls an untapped creature with power 2 or
//! less.
// End of the generated card header.
// Provisional (unread 996c49490160, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggJailer
    .abilities(&[Ability::rule_change(&RuleChange {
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
                power_at_most(2),
            ]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();

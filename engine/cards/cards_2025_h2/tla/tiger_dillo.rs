// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiger-Dillo {1}{R}
//! Creature — Cat Armadillo, 4/3
//!
//! This creature can't attack or block unless you control another creature with power 4 or greater.
// End of the generated card header.
// Phase draft e3dd7a80f606: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigerDillo
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(4),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

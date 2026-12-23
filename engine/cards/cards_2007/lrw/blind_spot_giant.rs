// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind-Spot Giant {2}{R}
//! Creature — Giant Warrior, 4/3
//!
//! This creature can't attack or block unless you control another Giant.
// End of the generated card header.
// Phase draft dd21ca05a034: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindSpotGiant
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Giant),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

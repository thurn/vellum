// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Castaways {1}{B}
//! Creature — Human Pirate, 2/3
//!
//! This creature can't attack unless you control an artifact.
// End of the generated card header.
// Phase draft 8f74bacd5bb7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateCastaways
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: None,
        },
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Headstrong Brute {2}{R}
//! Creature — Orc Pirate, 3/3
//!
//! This creature can't block.
//! This creature has menace as long as you control another Pirate.
// End of the generated card header.
// Phase draft 909b3ae4a565: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadstrongBrute
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Pirate),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamcaller Siren {2}{U}{U}
//! Creature — Siren Pirate, 3/3
//!
//! Flash
//! Flying
//! This creature can block only creatures with flying.
//! When this creature enters, if you control another Pirate, tap up to two target nonland
//! permanents.
// End of the generated card header.
// Provisional (unread c43e2689295c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamcallerSiren
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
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
            ))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Singer of Swift Rivers {1}{G}{U}
//! Creature — Merfolk Shaman, 3/2
//!
//! Flash
//! When this creature enters, put a shield counter on another target creature you control. (If it
//! would be dealt damage or destroyed, remove a shield counter from it instead.)
//! You may cast Merfolk spells as though they had flash.
// End of the generated card header.
// Provisional (unread a102b4a277ee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SingerOfSwiftRivers
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::Shield, 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Subtype(Subtype::Merfolk)),
            when: When::AsInstant,
        }),
    ])
    .card();

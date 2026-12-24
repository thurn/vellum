// Generated from the card store by `just card header`: notes go below the end marker.
//! Rattlechains {1}{U}
//! Creature — Spirit, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, target Spirit gains hexproof until end of turn.
//! You may cast Spirit spells as though they had flash.
// End of the generated card header.
// Provisional (unread fa39e238c5d4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rattlechains
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Spirit),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Subtype(Subtype::Spirit)),
            when: When::AsInstant,
        }),
    ])
    .card();

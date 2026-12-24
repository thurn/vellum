// Generated from the card store by `just card header`: notes go below the end marker.
//! Tears of Valakut {1}{R}
//! Instant
//!
//! This spell can't be countered.
//! Tears of Valakut deals 5 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 1d379b9961eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TearsOfValakut
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();

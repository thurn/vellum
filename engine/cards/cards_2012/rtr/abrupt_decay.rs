// Generated from the card store by `just card header`: notes go below the end marker.
//! Abrupt Decay {B}{G}
//! Instant
//!
//! This spell can't be countered.
//! Destroy target nonland permanent with mana value 3 or less.
// End of the generated card header.
// Phase draft 614ab26e6109: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbruptDecay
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
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Rend {W}{U}{B}
//! Instant
//!
//! This spell can't be countered.
//! Destroy target nonland permanent.
// End of the generated card header.
// Provisional (unread f31c62518712, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidRend
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card();

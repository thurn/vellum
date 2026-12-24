// Generated from the card store by `just card header`: notes go below the end marker.
//! Wreak Havoc {2}{R}{G}
//! Sorcery
//!
//! This spell can't be countered.
//! Destroy target artifact or land.
// End of the generated card header.
// Provisional (unread 7a99f997727f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WreakHavoc
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

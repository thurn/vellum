// Generated from the card store by `just card header`: notes go below the end marker.
//! This Town Ain't Big Enough {4}{U}
//! Instant
//!
//! This spell costs {3} less to cast if it targets a permanent you control.
//! Return up to two target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread b74050b4e568, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThisTownAintBigEnough
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

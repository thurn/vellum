// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Pathmage {2}{U}
//! Creature — Octopus Wizard, 1/2
//!
//! This creature can't be blocked.
//! {T}, Sacrifice this creature: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 81984b6d8d23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidPathmage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

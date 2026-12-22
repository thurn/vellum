// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Pathmage {2}{U}
//! Creature — Octopus Wizard, 1/2
//!
//! This creature can't be blocked.
//! {T}, Sacrifice this creature: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 81984b6d8d23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

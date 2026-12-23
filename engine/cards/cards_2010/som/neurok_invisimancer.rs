// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Invisimancer {1}{U}{U}
//! Creature — Human Wizard, 2/1
//!
//! This creature can't be blocked.
//! When this creature enters, target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 37929123e8aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokInvisimancer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS)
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

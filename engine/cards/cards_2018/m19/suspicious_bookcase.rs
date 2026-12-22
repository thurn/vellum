// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspicious Bookcase {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {3}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 165fe514b84f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuspiciousBookcase
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ))],
    )
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspicious Bookcase {2}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {3}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 165fe514b84f, rulings, ui): `just set debt` says what is left to settle.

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

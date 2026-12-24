// Generated from the card store by `just card header`: notes go below the end marker.
//! Phase Dolphin {2}{U}
//! Creature — Elemental Whale, 1/4
//!
//! Whenever this creature attacks, another target attacking creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 552d7bbec422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhaseDolphin
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

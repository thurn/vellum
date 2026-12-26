// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Wheelsmith {1}{R}{W}
//! Creature — Dwarf Pilot, 3/2
//!
//! Whenever this creature becomes tapped, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 56b98bbc7c82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeWheelsmith
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();

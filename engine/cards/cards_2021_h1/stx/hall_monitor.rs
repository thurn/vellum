// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall Monitor {R}
//! Creature — Lizard Shaman, 1/1
//!
//! Haste
//! {1}{R}, {T}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 89eb9d460b17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallMonitor
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

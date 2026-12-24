// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainwhip Cyclops {4}{R}
//! Creature — Cyclops Warrior, 4/4
//!
//! {3}{R}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread eecda14caa6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainwhipCyclops
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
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

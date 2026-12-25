// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinen of Fear's Chill {4}{B}
//! Creature — Spirit, 3/2
//!
//! This creature can't block.
//! Channel — {1}{B}, Discard this card: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 5d5d54433d3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinenOfFearsChill
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::channel(mana("{1}{B}"))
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

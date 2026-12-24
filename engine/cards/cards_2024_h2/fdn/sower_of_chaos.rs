// Generated from the card store by `just card header`: notes go below the end marker.
//! Sower of Chaos {3}{R}
//! Creature — Devil, 4/3
//!
//! {2}{R}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SowerOfChaos
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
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

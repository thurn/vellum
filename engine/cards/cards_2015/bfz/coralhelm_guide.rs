// Generated from the card store by `just card header`: notes go below the end marker.
//! Coralhelm Guide {1}{U}
//! Creature — Merfolk Scout Ally, 2/1
//!
//! {4}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 67ae403d5c3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralhelmGuide
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

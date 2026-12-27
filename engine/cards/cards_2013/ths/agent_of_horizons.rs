// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Horizons {2}{G}
//! Creature — Human Rogue, 3/2
//!
//! {2}{U}: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfHorizons
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

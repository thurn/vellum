// Generated from the card store by `just card header`: notes go below the end marker.
//! Passwall Adept {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {2}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread b5993e15f461, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PasswallAdept
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}")))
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

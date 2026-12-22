// Generated from the card store by `just card header`: notes go below the end marker.
//! Passwall Adept {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {2}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft b5993e15f461: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Amphin Pathmage {3}{U}
//! Creature — Salamander Wizard, 3/2
//!
//! {2}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 7a38c2839e10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmphinPathmage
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

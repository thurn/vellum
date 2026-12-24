// Generated from the card store by `just card header`: notes go below the end marker.
//! Amphin Pathmage {3}{U}
//! Creature — Salamander Wizard, 3/2
//!
//! {2}{U}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 7a38c2839e10, rulings, ui): `just set debt` says what is left to settle.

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

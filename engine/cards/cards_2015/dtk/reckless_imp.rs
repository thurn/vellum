// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Imp {2}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! This creature can't block.
//! Dash {1}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread ea4800e4d834, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessImp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{1}{B}"))])
    .card();

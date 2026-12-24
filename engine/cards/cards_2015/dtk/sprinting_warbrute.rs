// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprinting Warbrute {4}{R}
//! Creature — Ogre Berserker, 5/4
//!
//! This creature attacks each combat if able.
//! Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread 3a4dc654a204, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SprintingWarbrute
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{3}{R}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprinting Warbrute {4}{R}
//! Creature — Ogre Berserker, 5/4
//!
//! This creature attacks each combat if able.
//! Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 3a4dc654a204: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

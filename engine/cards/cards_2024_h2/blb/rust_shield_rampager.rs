// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust-Shield Rampager {3}{G}
//! Creature — Raccoon Warrior, 4/4
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Phase draft 851edf2bed09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustShieldRampager
    .abilities(&[
        Ability::offspring(),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

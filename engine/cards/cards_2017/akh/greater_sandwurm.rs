// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Sandwurm {5}{G}{G}
//! Creature — Wurm, 7/7
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 4c2c749cc8cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterSandwurm
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();

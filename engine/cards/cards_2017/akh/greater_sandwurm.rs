// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Sandwurm {5}{G}{G}
//! Creature — Wurm, 7/7
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 4c2c749cc8cb, rulings, ui): `just set debt` says what is left to settle.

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

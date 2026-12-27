// Generated from the card store by `just card header`: notes go below the end marker.
//! Howlgeist {5}{G}
//! Creature — Spirit Wolf, 4/2
//!
//! Creatures with power less than this creature's power can't block it.
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Howlgeist
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::LesserPower)),
        Ability::undying(),
    ])
    .card();

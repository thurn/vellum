// Generated from the card store by `just card header`: notes go below the end marker.
//! Linebreaker Baloth {3}{G}{G}
//! Creature — Beast, 4/5
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LinebreakerBaloth
    .abilities(&[
        Ability::enlist(),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .card();

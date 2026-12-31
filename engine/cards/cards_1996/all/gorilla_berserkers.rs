// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla Berserkers {3}{G}{G}
//! Creature — Ape Berserker, 2/3
//!
//! Trample; rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for
//! each creature blocking it beyond the first.)
//! This creature can't be blocked except by three or more creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaBerserkers
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rampage(2),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
    ])
    .card();

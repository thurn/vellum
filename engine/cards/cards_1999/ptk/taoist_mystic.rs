// Generated from the card store by `just card header`: notes go below the end marker.
//! Taoist Mystic {2}{G}
//! Creature — Human Mystic, 2/2
//!
//! This creature can't be blocked by creatures with horsemanship.
// End of the generated card header.
// Provisional (unread 49f372d55e23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaoistMystic
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::HORSEMANSHIP)),
    ))])
    .card();

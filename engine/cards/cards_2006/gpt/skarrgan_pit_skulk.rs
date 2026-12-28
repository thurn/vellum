// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrgan Pit-Skulk {G}
//! Creature — Human Warrior, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Creatures with power less than this creature's power can't block it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrganPitSkulk
    .abilities(&[
        Ability::bloodthirst(1),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::LesserPower,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

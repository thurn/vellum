// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Hullbreachers {2}{W}
//! Creature — Klingon Warrior, 2/2
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Flying
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
// End of the generated card header.
// Provisional (unread 7cdf3b17a86e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialHullbreachers
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::battle_cry(), Ability::SQUAD])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Incorrigible Youths {3}{R}{R}
//! Creature — Vampire, 4/3
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread e0489bd17f7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncorrigibleYouths
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{R}"))])
    .card();

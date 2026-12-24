// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitchen Imp {3}{B}
//! Creature — Imp, 2/2
//!
//! Flying, haste
//! Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 6f8b1d8bdd18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitchenImp
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{B}"))])
    .card();

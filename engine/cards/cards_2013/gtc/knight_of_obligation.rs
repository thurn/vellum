// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Obligation {3}{W}
//! Creature — Human Knight, 2/4
//!
//! Vigilance
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Provisional (unread c95960f65ad0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfObligation
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::EXTORT])
    .card();

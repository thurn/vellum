// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Obligation {3}{W}
//! Creature — Human Knight, 2/4
//!
//! Vigilance
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
// End of the generated card header.
// Phase draft c95960f65ad0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfObligation
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::EXTORT])
    .card();

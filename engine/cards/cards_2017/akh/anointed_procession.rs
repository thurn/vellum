// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointed Procession {3}{W}
//! Enchantment
//!
//! If an effect would create one or more tokens under your control, it creates twice that many of
//! those tokens instead.
// End of the generated card header.
// Phase draft 5bb56f9d0507: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnointedProcession
    .abilities(&[Ability::replacing(&Replacement::tokens_created(
        Players::You,
        Rewrite::Multiply(2),
    ))])
    .card();

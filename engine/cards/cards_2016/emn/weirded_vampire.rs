// Generated from the card store by `just card header`: notes go below the end marker.
//! Weirded Vampire {3}{B}
//! Creature — Vampire Horror, 3/3
//!
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 08432880ea4c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeirdedVampire
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();

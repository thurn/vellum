// Generated from the card store by `just card header`: notes go below the end marker.
//! Weirded Vampire {3}{B}
//! Creature — Vampire Horror, 3/3
//!
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 08432880ea4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeirdedVampire
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Twins of Maurer Estate {4}{B}
//! Creature — Vampire, 3/5
//!
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 7ddb532583eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinsOfMaurerEstate
    .abilities(&[Ability::madness()])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card();

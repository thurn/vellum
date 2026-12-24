// Generated from the card store by `just card header`: notes go below the end marker.
//! Segmented Krotiq {5}{G}
//! Creature — Insect, 6/5
//!
//! Megamorph {6}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 32e6f60852d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SegmentedKrotiq
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{6}{G}")))])
    .card();

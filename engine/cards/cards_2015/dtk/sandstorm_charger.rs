// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm Charger {4}{W}
//! Creature — Beast, 3/4
//!
//! Megamorph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 3d833cc1c9aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstormCharger
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{W}")))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikewheel Acrobat {3}{R}
//! Creature — Human Rogue, 5/2
//!
//! Spectacle {2}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
// End of the generated card header.
// Provisional (unread 2d39f2448705, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikewheelAcrobat
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{2}{R}"))])
    .card();

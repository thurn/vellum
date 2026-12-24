// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Gourna {3}{G}{G}
//! Creature — Beast, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 0e316996e70d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingGourna
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{G}")))])
    .card();

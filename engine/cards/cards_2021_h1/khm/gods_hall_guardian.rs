// Generated from the card store by `just card header`: notes go below the end marker.
//! Gods' Hall Guardian {5}{W}
//! Creature — Cat, 3/6
//!
//! Vigilance
//! Foretell {3}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread bb35492b97b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodsHallGuardian
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::foretell()])
    .casting(&[CastingOption::Foretell(mana("{3}{W}"))])
    .card();

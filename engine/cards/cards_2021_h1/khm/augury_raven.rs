// Generated from the card store by `just card header`: notes go below the end marker.
//! Augury Raven {3}{U}
//! Creature — Bird, 3/3
//!
//! Flying
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 648ae3ab1945, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuguryRaven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::foretell()])
    .casting(&[CastingOption::Foretell(mana("{1}{U}"))])
    .card();

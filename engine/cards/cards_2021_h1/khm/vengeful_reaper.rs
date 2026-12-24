// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Reaper {3}{B}
//! Creature — Angel Cleric, 2/3
//!
//! Flying, deathtouch, haste
//! Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 2943c9795e41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulReaper
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[Ability::foretell()])
    .casting(&[CastingOption::Foretell(mana("{1}{B}"))])
    .card();

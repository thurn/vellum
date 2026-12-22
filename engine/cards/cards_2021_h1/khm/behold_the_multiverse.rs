// Generated from the card store by `just card header`: notes go below the end marker.
//! Behold the Multiverse {3}{U}
//! Instant
//!
//! Scry 2, then draw two cards.
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 25d603f3cc87: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeholdTheMultiverse
    .abilities(&[
        Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 2)])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{U}"))])
    .card();

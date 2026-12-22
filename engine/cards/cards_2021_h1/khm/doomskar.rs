// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures.
//! Foretell {1}{W}{W} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft d13340bba6ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doomskar
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{W}{W}"))])
    .card();

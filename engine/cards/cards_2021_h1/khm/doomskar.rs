// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures.
//! Foretell {1}{W}{W} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread d13340bba6ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doomskar
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{W}{W}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Saw It Coming {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 9184f4b9921f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SawItComing
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{U}"))])
    .card();

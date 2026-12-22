// Generated from the card store by `just card header`: notes go below the end marker.
//! Saw It Coming {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 9184f4b9921f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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

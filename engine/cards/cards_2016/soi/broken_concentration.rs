// Generated from the card store by `just card header`: notes go below the end marker.
//! Broken Concentration {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Madness {3}{U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 92f2aebe7184: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokenConcentration
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{U}"))])
    .card();

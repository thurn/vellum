// Generated from the card store by `just card header`: notes go below the end marker.
//! Just the Wind {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Madness {U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft a4217f7d2b0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JustTheWind
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{U}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Departure {U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 7b076fd1bd82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentDeparture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{U}"),
        parts: &[],
    }])
    .card();

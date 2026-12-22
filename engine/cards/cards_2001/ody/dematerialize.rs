// Generated from the card store by `just card header`: notes go below the end marker.
//! Dematerialize {3}{U}
//! Sorcery
//!
//! Return target permanent to its owner's hand.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft c008c455ff91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dematerialize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}{U}"),
        parts: &[],
    }])
    .card();

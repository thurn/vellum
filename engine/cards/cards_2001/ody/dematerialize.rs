// Generated from the card store by `just card header`: notes go below the end marker.
//! Dematerialize {3}{U}
//! Sorcery
//!
//! Return target permanent to its owner's hand.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread c008c455ff91, rulings, ui): `just set debt` says what is left to settle.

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

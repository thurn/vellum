// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidespout Tyrant {5}{U}{U}{U}
//! Creature — Djinn, 5/5
//!
//! Flying
//! Whenever you cast a spell, return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 61aa827b76c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidespoutTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();

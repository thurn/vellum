// Generated from the card store by `just card header`: notes go below the end marker.
//! Gone Missing {4}{U}
//! Sorcery
//!
//! Put target permanent on top of its owner's library.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread c5c2e131aba5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::GoneMissing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            investigate(),
        ]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Nowhere {U}{U}
//! Sorcery — Arcane
//!
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread bd29fb262f19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfNowhere
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&return_to_hand(target()))])
    .card();

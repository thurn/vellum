// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Twister {4}{G}{G}
//! Sorcery
//!
//! Destroy target permanent.
// End of the generated card header.
// Provisional (unread 7132024f214f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertTwister
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
